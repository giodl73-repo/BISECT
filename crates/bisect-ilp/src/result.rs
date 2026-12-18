//! ILP solver result types.
//!
//! `IlpResult` carries the outcome of a solve attempt, including the
//! assignment plan (if solved), solver status, and audit metadata.


pub use bisect_ilp_contract::{IlpResult, SolverStatus};

// ── L0 inline unit tests ──────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn make_result(status: SolverStatus, plan: Option<HashMap<usize, usize>>) -> IlpResult {
        IlpResult {
            status,
            plan,
            optimal_ec: None,
            solve_time_secs: 0.0,
            n_variables: 0,
            n_constraints: 0,
            solver_used: String::new(),
            solver_version: String::new(),
            branch_and_cut: None,
        }
    }

    #[test]
    fn ilp_result_debug_derives() {
        // Verify that Debug is derived and produces non-empty output.
        let r = make_result(SolverStatus::FormulationOnly, None);
        let s = format!("{:?}", r);
        assert!(!s.is_empty());
        assert!(s.contains("FormulationOnly"));
    }

    #[test]
    fn solver_status_clone_and_eq() {
        let s1 = SolverStatus::Optimal;
        let s2 = s1.clone();
        assert_eq!(s1, s2);
    }

    #[test]
    fn solver_status_gap_reached_carries_value() {
        let s = SolverStatus::GapReached {
            achieved_gap: 0.005,
        };
        if let SolverStatus::GapReached { achieved_gap } = s {
            assert!((achieved_gap - 0.005).abs() < 1e-10);
        } else {
            panic!("expected GapReached");
        }
    }

    #[test]
    fn ilp_result_with_plan_is_some() {
        let mut plan = HashMap::new();
        plan.insert(0usize, 0usize);
        plan.insert(1, 1);
        let r = make_result(SolverStatus::Optimal, Some(plan.clone()));
        assert!(r.plan.is_some());
        assert_eq!(r.plan.unwrap().len(), 2);
    }

    #[test]
    fn ilp_result_no_plan_is_none() {
        let r = make_result(SolverStatus::Infeasible, None);
        assert!(r.plan.is_none());
    }

    #[test]
    fn all_solver_status_variants_debug() {
        // Smoke test: all variants can be formatted.
        let variants: Vec<SolverStatus> = vec![
            SolverStatus::Optimal,
            SolverStatus::TimeoutWithSolution,
            SolverStatus::GapReached { achieved_gap: 0.01 },
            SolverStatus::Infeasible,
            SolverStatus::FallbackMetis,
            SolverStatus::FormulationOnly,
            SolverStatus::SubprocessNotImplemented,
            SolverStatus::BranchAndCutNotImplemented,
        ];
        for v in variants {
            let s = format!("{:?}", v);
            assert!(!s.is_empty());
        }
    }

    #[test]
    fn solver_status_json_uses_stable_kebab_case_tag() {
        let status = SolverStatus::GapReached {
            achieved_gap: 0.005,
        };
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#"{"status":"gap-reached","achieved_gap":0.005}"#);
        let decoded: SolverStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, status);
    }

    #[test]
    fn ilp_result_json_round_trips_without_branch_and_cut() {
        let result = IlpResult {
            status: SolverStatus::FormulationOnly,
            plan: None,
            optimal_ec: None,
            solve_time_secs: 0.0,
            n_variables: 10,
            n_constraints: 20,
            solver_used: "formulation_only".to_string(),
            solver_version: String::new(),
            branch_and_cut: None,
        };
        let json = serde_json::to_string(&result).unwrap();
        let decoded: IlpResult = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, result);
    }
}
