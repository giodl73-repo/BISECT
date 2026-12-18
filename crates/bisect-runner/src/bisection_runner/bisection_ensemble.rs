use super::*;
use bisect_ensemble_contract::{RecomPercentileRequest, RecomPercentileSampler};

// ── BisectionEnsemble ─────────────────────────────────────────────────────────

/// Split a subgraph using a local ReCom 2-way ensemble.
///
/// Runs `ensemble_steps` ReCom steps starting from the initial METIS bisection,
/// collects all accepted plans, sorts by edge cut, and returns the plan at
/// rank `floor(p * accepted_count)`.
///
/// This replaces the single METIS call at each bisection tree node with a
/// local feasibility sample. Target populations retain the prescribed seat ratio,
/// including unequal splits; feasibility is still limited by the input graph.
pub fn split_subgraph_bisection_ensemble(
    sampler: RecomPercentileSampler,
    adjacency: &[Vec<usize>],
    vwgt: &[i64],
    edge_weights: &HashMap<(usize, usize), f64>,
    tract_indices: &HashSet<usize>,
    ufactor: f64,
    niter: u32,
    base_seed: Option<u64>,
    tpwgts: Option<Vec<f32>>,
    ensemble_steps: usize,
    p: f64,
) -> Result<(HashSet<usize>, HashSet<usize>), String> {
    split_subgraph_bisection_ensemble_tuned(sampler, adjacency,vwgt,edge_weights,tract_indices,ufactor,niter,base_seed,tpwgts,ensemble_steps,p,"cut",1)
}

/// Explicit METIS initialization; local sampling retains the same policy.
#[allow(clippy::too_many_arguments)]
pub fn split_subgraph_bisection_ensemble_tuned(
    sampler: RecomPercentileSampler,
    adjacency:&[Vec<usize>],vwgt:&[i64],edge_weights:&HashMap<(usize,usize),f64>,
    tract_indices:&HashSet<usize>,ufactor:f64,niter:u32,base_seed:Option<u64>,
    tpwgts:Option<Vec<f32>>,ensemble_steps:usize,p:f64,objective:&str,trials:u32,
) -> Result<(HashSet<usize>,HashSet<usize>),String> {
    if !["cut","volume"].contains(&objective) || !(1..=100).contains(&trials) {
        return Err("Invalid local ensemble METIS initialization controls.".into());
    }

    // Fall back to standard METIS bisection for very small regions.
    if tract_indices.len() <= 4 {
        return split_subgraph_tuned(
            adjacency,
            vwgt,
            1,
            edge_weights,
            tract_indices,
            ufactor,
            niter,
            base_seed,
            tpwgts,
            None, objective, trials,
        );
    }

    // Build local subgraph.
    let mut sorted: Vec<usize> = tract_indices.iter().copied().collect();
    sorted.sort_unstable();
    let global_to_local: HashMap<usize, u32> = sorted
        .iter()
        .enumerate()
        .map(|(i, &g)| (g, i as u32))
        .collect();

    let local_adj: Vec<Vec<u32>> = sorted
        .iter()
        .map(|&g| {
            adjacency[g]
                .iter()
                .filter_map(|&nb| global_to_local.get(&nb).copied())
                .collect()
        })
        .collect();
    let local_pop: Vec<i64> = sorted.iter().map(|&g| vwgt[g]).collect();

    // Seed initial partition via METIS bisection.
    let (init_left, _) = split_subgraph_tuned(
        adjacency,
        vwgt,
        1,
        edge_weights,
        tract_indices,
        ufactor,
        niter,
        base_seed,
        tpwgts.clone(),
        None, objective, trials,
    )?;
    let initial_assignment: Vec<u32> = sorted
        .iter()
        .map(|g| if init_left.contains(g) { 1 } else { 2 })
        .collect();

    let target_populations = tpwgts.as_ref().map(|weights| {
        let total: f64 = local_pop.iter().map(|&population| population as f64).sum();
        [weights[0] as f64 * total, weights[1] as f64 * total]
    });
    let chosen = sampler(RecomPercentileRequest {
        adjacency: local_adj,
        population: local_pop,
        initial_assignment,
        target_populations,
        tolerance: ufactor - 1.0,
        seed: base_seed.unwrap_or(0xDEAD_BEEF_CAFE_1234),
        steps: ensemble_steps,
        percentile: p,
    });

    let left: HashSet<usize> = sorted
        .iter()
        .enumerate()
        .filter(|(i, _)| chosen[*i] == 1)
        .map(|(_, &g)| g)
        .collect();
    let right: HashSet<usize> = sorted
        .iter()
        .enumerate()
        .filter(|(i, _)| chosen[*i] == 2)
        .map(|(_, &g)| g)
        .collect();
    Ok((left, right))
}
