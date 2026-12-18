use crate::{run_smc, SmcConfig};
use std::collections::HashMap;

// ── SMC-Percentile (SmcPercentile spec accepted 3.88/4) ───────────────────────

/// Derive the SMC-specific base seed from the run base seed.
///
/// Uses SHA-256("SMCP_RUN_" || base_seed:u64le) → u64le to produce a seed
/// that is independent from all other compositor seeds derived from the same
/// base. This prevents cross-mode seed correlation.
pub(crate) fn derive_smcp_seed(base_seed: u64) -> u64 {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    h.update(b"SMCP_RUN_");
    h.update(base_seed.to_le_bytes());
    let d = h.finalize();
    u64::from_le_bytes(d[..8].try_into().unwrap())
}

/// Run the SMC weighted ensemble and select the plan at the p-th weighted EC quantile.
///
/// Uses the native weighted particle sampler. A finite sample and its numerical
/// diagnostics do not establish distribution calibration or global optimality.
///
/// Selection rule (per spec §4.2):
/// - For each particle i, compute EC and record (ec, i, plans[i]).
/// - Sort by (ec ASC, i ASC) for determinism on ties.
/// - Walk the sorted list accumulating weights[orig_idx].
/// - Return the first plan where cumulative_weight >= p.
/// - Special case p=0.0: return first particle with weight > 0.0 (lowest-EC positive-weight plan).
/// - Zero-weight particles are never selected; no positive weight is an error.
pub fn run_smc_percentile(
    adjacency: &[Vec<usize>],
    vertex_weights: &[i64],
    num_districts: usize,
    base_seed: u64,
    n_particles: usize,
    p: f64,
    resample_threshold: f64,
) -> Result<HashMap<usize, usize>, String> {
    run_smc_percentile_with_evidence(
        adjacency,
        vertex_weights,
        num_districts,
        base_seed,
        n_particles,
        p,
        resample_threshold,
    )
    .map(|result| result.0)
}

/// Same native SMC selection, with the ranked weight ledger and diagnostics.
pub fn run_smc_percentile_with_evidence(
    adjacency: &[Vec<usize>],
    vertex_weights: &[i64],
    num_districts: usize,
    base_seed: u64,
    n_particles: usize,
    p: f64,
    resample_threshold: f64,
) -> Result<(HashMap<usize, usize>, serde_json::Value), String> {
    if !p.is_finite() || !(0.0..=1.0).contains(&p) {
        return Err("Invalid SMC percentile.".into());
    }

    let smc_base_seed = derive_smcp_seed(base_seed);

    let config = SmcConfig {
        n_particles,
        resample_threshold,
        pop_tolerance: 0.005,
        base_seed: smc_base_seed,
    };

    let result = run_smc(adjacency, vertex_weights, num_districts, config)
        .map_err(|e| format!("run_smc failed: {e}"))?;

    // For each particle i, compute EC and record (ec, i, plans[i].clone()).
    let mut ranked: Vec<(usize, usize, Vec<u32>)> = result
        .plans
        .iter()
        .enumerate()
        .map(|(i, plan)| {
            let asgn: HashMap<usize, usize> = plan
                .iter()
                .enumerate()
                .map(|(v, &d)| (v, d as usize))
                .collect();
            let ec = count_edge_cuts(&asgn, adjacency);
            (ec, i, plan.clone())
        })
        .collect();

    // Sort by (ec ASC, i ASC) for determinism.
    ranked.sort_by(|(e1, i1, _), (e2, i2, _)| e1.cmp(e2).then(i1.cmp(i2)));

    // Check whether any weight is positive.
    let total_weight: f64 = result.weights.iter().sum();
    if !total_weight.is_finite()
        || total_weight < 1e-300
        || result.weights.iter().any(|w| !w.is_finite() || *w < 0.0)
    {
        return Err("SMC has no finite positive particle weight.".into());
    }

    // Walk sorted list accumulating weights by original particle index.
    let mut cumulative = 0.0f64;
    let mut selected: Option<Vec<u32>> = None;
    let mut selected_index = None;

    for (_, orig_idx, plan) in &ranked {
        let w = result.weights[*orig_idx];
        if w <= 0.0 {
            continue;
        }
        if p == 0.0 {
            // p=0.0: return first positive-weight plan (lowest EC with w > 0).
            if w > 0.0 {
                selected = Some(plan.clone());
                selected_index = Some(*orig_idx);
                break;
            }
        } else {
            cumulative += w;
            if cumulative >= p {
                selected = Some(plan.clone());
                selected_index = Some(*orig_idx);
                break;
            }
        }
    }

    // Fallback: if nothing selected (e.g. p=1.0 with rounding), take last.
    let chosen = selected.unwrap_or_else(|| {
        let (_, index, plan) = ranked
            .iter()
            .rev()
            .find(|(_, index, _)| result.weights[*index] > 0.0)
            .expect("positive particle weight checked");
        selected_index = Some(*index);
        plan.clone()
    });

    // Convert Vec<u32> → HashMap<usize, usize>.
    let assignment: HashMap<usize, usize> = chosen
        .iter()
        .enumerate()
        .map(|(i, &d)| (i, d as usize))
        .collect();

    let selected_index = selected_index.expect("selected positive particle");
    let evidence = serde_json::json!({
        "method":"smc-percentile", "rng":"chacha12-u64-v1", "objective":"unweighted-edge-cut",
        "base_seed":base_seed.to_string(), "sampler_seed":smc_base_seed.to_string(),
        "particles":n_particles, "percentile":p, "resample_threshold":resample_threshold,
        "sampler_tolerance":0.005, "tolerance_basis":"remaining-component-total", "math":"libm-exp-log-v1",
        "selected_particle":selected_index, "selected_edge_cut":count_edge_cuts(&assignment, adjacency),
        "resample_count":result.resample_count, "resample_rounds":result.resample_rounds,
        "ess_trace":result.ess_trace,
        "ranked_particles":ranked.iter().map(|(cut,index,_)|serde_json::json!({"particle":index,"edge_cut":cut,"weight":result.weights[*index]})).collect::<Vec<_>>()
    });
    Ok((assignment, evidence))
}

fn count_edge_cuts(assignment: &HashMap<usize, usize>, adj: &[Vec<usize>]) -> usize {
    rgraph_core::undirected_edge_cut_by(adj, |node| assignment.get(&node).copied().unwrap_or(0))
        .expect("validated bisection-runner adjacency")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smc_percentile_evidence_has_positive_selected_weight() {
        let adj = vec![vec![1usize], vec![0, 2], vec![1, 3], vec![2]];
        for p in [0.0, 0.5, 1.0] {
            let (plan, evidence) =
                run_smc_percentile_with_evidence(&adj, &[100; 4], 2, 42, 32, p, 0.5).unwrap();
            let chosen = evidence["selected_particle"].as_u64().unwrap();
            assert!(
                evidence["ranked_particles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|entry| entry["particle"].as_u64() == Some(chosen))
                    .unwrap()["weight"]
                    .as_f64()
                    .unwrap()
                    > 0.0
            );
            assert_eq!(
                evidence["selected_edge_cut"].as_u64().unwrap() as usize,
                count_edge_cuts(&plan, &adj)
            );
        }
        assert!(run_smc_percentile(&adj, &[100; 4], 2, 42, 32, f64::NAN, 0.5).is_err());
        assert!(run_smc_percentile(&adj, &[100; 4], 2, 42, 32, 1.01, 0.5).is_err());
    }

    // ── SMC-Percentile tests (SeedCompositor::SmcPercentile) ─────────────────

    // L0: 4-node path k=2, n_particles=50: returns valid 2-district plan.
    #[test]
    fn smc_percentile_produces_valid_k2_partition() {
        let adj = vec![vec![1usize], vec![0, 2], vec![1, 3], vec![2]];
        let pop = vec![100i64; 4];
        let result = run_smc_percentile(&adj, &pop, 2, 42, 50, 0.5, 0.5)
            .expect("smc_percentile must succeed on 4-node path");
        // All 4 tracts assigned
        assert_eq!(result.len(), 4, "all 4 tracts must be in the result");
        // Exactly 2 distinct districts
        let districts: std::collections::HashSet<usize> = result.values().copied().collect();
        assert_eq!(districts.len(), 2, "must produce exactly 2 districts");
    }

    // L0: p=0.0 plan has EC <= p=1.0 plan (min-EC <= max-EC ordering).
    #[test]
    fn smc_percentile_p0_le_p1_ec() {
        let adj = vec![vec![1usize], vec![0, 2], vec![1, 3], vec![2]];
        let pop = vec![100i64; 4];
        let plan_p0 =
            run_smc_percentile(&adj, &pop, 2, 99, 50, 0.0, 0.5).expect("p=0.0 must succeed");
        let plan_p1 =
            run_smc_percentile(&adj, &pop, 2, 99, 50, 1.0, 0.5).expect("p=1.0 must succeed");
        let ec_p0 = count_edge_cuts(&plan_p0, &adj);
        let ec_p1 = count_edge_cuts(&plan_p1, &adj);
        assert!(
            ec_p0 <= ec_p1,
            "p=0.0 (min) EC={ec_p0} must be <= p=1.0 (max) EC={ec_p1}"
        );
    }

    // L0: same seed -> same result (determinism).
    #[test]
    fn smc_percentile_deterministic() {
        let adj = vec![vec![1usize], vec![0, 2], vec![1, 3], vec![2]];
        let pop = vec![100i64; 4];
        let run = || {
            run_smc_percentile(&adj, &pop, 2, 77, 30, 0.5, 0.5)
                .expect("smc_percentile must succeed")
        };
        let a1 = run();
        let a2 = run();
        assert_eq!(a1, a2, "same base_seed must produce identical results");
    }

    // L0: derive_smcp_seed(42) != 42 and != derive_smcp_seed(0).
    #[test]
    fn smc_percentile_smcp_seed_distinct_from_base() {
        let seed_42 = derive_smcp_seed(42);
        let seed_0 = derive_smcp_seed(0);
        assert_ne!(
            seed_42, 42u64,
            "derive_smcp_seed(42) must differ from raw 42"
        );
        assert_ne!(
            seed_42, seed_0,
            "derive_smcp_seed(42) must differ from derive_smcp_seed(0)"
        );
    }

    // L0: p=0.0 returns a complete valid plan (all tracts assigned).
    // Tests the positive-weight-skip logic indirectly (on valid graph, all weights are positive).
    #[test]
    fn smc_percentile_zero_weight_skip() {
        let adj = vec![vec![1usize], vec![0, 2], vec![1, 3], vec![2]];
        let pop = vec![100i64; 4];
        let result =
            run_smc_percentile(&adj, &pop, 2, 55, 20, 0.0, 0.5).expect("p=0.0 must succeed");
        assert_eq!(
            result.len(),
            4,
            "p=0.0 must return a complete plan (4 tracts)"
        );
        let districts: std::collections::HashSet<usize> = result.values().copied().collect();
        assert_eq!(districts.len(), 2, "p=0.0 must produce exactly 2 districts");
    }

    // L2: NC 2020 calibrated distribution (requires real data).
    #[test]
    #[ignore]
    fn smc_percentile_nc_calibrated_distribution() {
        // Requires: data/2020/adjacency/north_carolina_adjacency_2020.pkl
        // Run SMC with n_particles=500 on NC 2020 k=14.
        // Verify: p=0.0 EC <= p=0.5 EC <= p=1.0 EC (distribution order).
        // Skipped unless --include-ignored is passed.
    }
}
