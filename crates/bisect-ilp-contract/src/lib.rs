//! Stable ILP formulation, solve result, certificate, and JSON report records.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DistrictComponents {
    pub district_id: usize,
    pub components: Vec<Vec<usize>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectivityCut {
    pub district_id: usize,
    pub component: Vec<usize>,
    pub outside_neighbors: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BranchAndCutMode {
    LazyCallback,
    IterativeSeparation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BranchAndCutSeparationStatus {
    NoViolatedCuts,
    ViolatedConnectivityCuts,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BranchAndCutCertificate {
    pub schema_version: String,
    pub mode: BranchAndCutMode,
    pub status: BranchAndCutSeparationStatus,
    pub k: usize,
    pub n_vertices: usize,
    pub cut_count: usize,
    pub disconnected_districts: Vec<usize>,
    pub cuts: Vec<ConnectivityCut>,
    pub lower_bound: Option<f64>,
    pub incumbent_objective: Option<f64>,
    pub optimality_gap: Option<f64>,
    pub solver_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact_search: Option<ExactSearchStats>,
    pub solver_mode_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExactSearchStats {
    pub search_strategy: String,
    pub search_limit_vertices: usize,
    pub nodes_visited: usize,
    pub pruned_by_bound: usize,
    pub pruned_by_population: usize,
    pub complete_assignments_checked: usize,
    pub connected_feasible_assignments: usize,
    pub incumbent_updates: usize,
}

/// Counts and summary of an ILP formulation (Phase 1: no actual MPS text).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IlpFormulation {
    /// Number of tracts (nodes in the adjacency graph).
    pub n_tracts: usize,
    /// Number of districts to partition into.
    pub k: usize,
    /// Number of binary x variables: n_tracts * k.
    pub n_binary_x: usize,
    /// Number of binary z variables: |E| undirected edges (t < t').
    pub n_binary_z: usize,
    /// Number of continuous flow variables: 2*|E|*k (directed arcs per district).
    pub n_flow_vars: usize,
    /// Total constraint count: coverage + balance + cut-linearization + MTZ.
    pub n_constraints: usize,
    /// Number of undirected edges in the graph.
    pub n_edges: usize,
    /// Human-readable summary of the formulation structure.
    pub formulation_summary: String,
}

impl IlpFormulation {
    /// Total variable count: binary x + binary z + continuous flow.
    pub fn n_variables(&self) -> usize {
        self.n_binary_x + self.n_binary_z + self.n_flow_vars
    }
}

/// Status of the ILP solve attempt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "status")]
pub enum SolverStatus {
    /// Provably optimal solution found. No valid plan has lower edge cuts.
    Optimal,
    /// Solve timed out but a feasible incumbent was found.
    /// `achieved_gap` in `IlpResult` records the remaining bound gap.
    TimeoutWithSolution,
    /// Solution is within the requested optimality gap (not proven exactly optimal).
    GapReached { achieved_gap: f64 },
    /// No valid plan exists under the given population balance constraints.
    Infeasible,
    /// Subgraph exceeded `max_tracts`; METIS was used instead.
    FallbackMetis,
    /// Phase 1 only: formulation generated and summarised, not solved.
    FormulationOnly,
    /// Subprocess solver not yet implemented (Phase 1 stub for GLPK/HiGHS).
    SubprocessNotImplemented,
    /// U.16 branch-and-cut mode selected, but no external solve loop has run yet.
    BranchAndCutNotImplemented,
}

/// Result of an ILP redistricting solve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IlpResult {
    /// Solver status.
    pub status: SolverStatus,
    /// Tract-to-district assignment (0-indexed). `None` if no solution was found.
    pub plan: Option<HashMap<usize, usize>>,
    /// Edge-cut count of the optimal/incumbent solution. `None` if not solved.
    pub optimal_ec: Option<usize>,
    /// Wall-clock solve time in seconds (0.0 if not attempted).
    pub solve_time_secs: f64,
    /// Total variable count from the formulation.
    pub n_variables: usize,
    /// Total constraint count from the formulation.
    pub n_constraints: usize,
    /// Identifier of the solver used (e.g. "glpk", "highs", "formulation_only").
    pub solver_used: String,
    /// Solver version string (empty if not available).
    pub solver_version: String,
    /// Optional U.16 branch-and-cut separation/certificate metadata.
    pub branch_and_cut: Option<BranchAndCutCertificate>,
}

pub const ILP_SOLVE_REPORT_SCHEMA_VERSION: &str = "ilp-solve-report-v1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IlpSolveReport {
    pub schema_version: String,
    pub audit_summary: IlpSolveAuditSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_artifact: Option<IlpModelArtifact>,
    pub formulation: IlpFormulation,
    pub result: IlpResult,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IlpSolveAuditSummary {
    pub outcome: String,
    pub proof_status: String,
    pub has_plan: bool,
    pub has_model_artifact: bool,
    pub has_branch_and_cut_certificate: bool,
    pub fallback_required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact_search_strategy: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IlpModelArtifact {
    pub format: String,
    pub path: String,
    pub sha256: String,
}

impl IlpSolveReport {
    pub fn new(formulation: IlpFormulation, result: IlpResult) -> Self {
        let audit_summary = IlpSolveAuditSummary::from_result(&result, false);
        Self {
            schema_version: ILP_SOLVE_REPORT_SCHEMA_VERSION.to_string(),
            audit_summary,
            model_artifact: None,
            formulation,
            result,
        }
    }

    pub fn with_model_artifact(
        formulation: IlpFormulation,
        result: IlpResult,
        model_artifact: IlpModelArtifact,
    ) -> Self {
        let audit_summary = IlpSolveAuditSummary::from_result(&result, true);
        Self {
            schema_version: ILP_SOLVE_REPORT_SCHEMA_VERSION.to_string(),
            audit_summary,
            model_artifact: Some(model_artifact),
            formulation,
            result,
        }
    }

    pub fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

impl IlpSolveAuditSummary {
    pub fn from_result(result: &IlpResult, has_model_artifact: bool) -> Self {
        let has_plan = result.plan.is_some();
        let has_branch_and_cut_certificate = result.branch_and_cut.is_some();
        let exact_search_strategy = result
            .branch_and_cut
            .as_ref()
            .and_then(|cert| cert.exact_search.as_ref())
            .map(|stats| stats.search_strategy.clone());

        let (outcome, proof_status) = match &result.status {
            SolverStatus::Optimal if exact_search_strategy.is_some() => {
                ("exact-plan", "proved-optimal")
            }
            SolverStatus::Optimal => ("solver-plan", "proved-optimal"),
            SolverStatus::TimeoutWithSolution => ("incumbent-plan", "timed-out"),
            SolverStatus::GapReached { .. } => ("incumbent-plan", "bounded-gap"),
            SolverStatus::Infeasible => ("infeasible", "proved-infeasible"),
            SolverStatus::FallbackMetis => ("fallback", "not-ilp-solved"),
            SolverStatus::FormulationOnly => ("formulation-only", "not-solved"),
            SolverStatus::SubprocessNotImplemented => ("not-implemented", "not-solved"),
            SolverStatus::BranchAndCutNotImplemented => ("not-implemented", "not-solved"),
        };

        Self {
            outcome: outcome.to_string(),
            proof_status: proof_status.to_string(),
            has_plan,
            has_model_artifact,
            has_branch_and_cut_certificate,
            fallback_required: !has_plan
                && !matches!(
                    result.status,
                    SolverStatus::Infeasible | SolverStatus::FallbackMetis
                ),
            exact_search_strategy,
        }
    }
}

pub fn solve_report_json(
    formulation: IlpFormulation,
    result: IlpResult,
) -> Result<String, serde_json::Error> {
    IlpSolveReport::new(formulation, result).to_json_string()
}

pub fn solve_report_json_with_model_artifact(
    formulation: IlpFormulation,
    result: IlpResult,
    model_artifact: IlpModelArtifact,
) -> Result<String, serde_json::Error> {
    IlpSolveReport::with_model_artifact(formulation, result, model_artifact).to_json_string()
}

/// Which solver backend to use.
#[derive(Debug, Clone)]
pub enum IlpSolver {
    /// No solver — only generate the formulation summary. Always available.
    FormulationOnly,
    /// Call `glpsol` subprocess if in PATH.
    Glpk { time_limit_secs: u64 },
    /// Call `highs` subprocess if in PATH.
    Highs { time_limit_secs: u64 },
    /// U.16 branch-and-cut mode. Phase 1 records separation metadata only.
    BranchAndCut {
        mode: BranchAndCutMode,
        incumbent_assignment: Option<Vec<usize>>,
        solver_name: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedModelArtifact {
    pub format: String,
    pub path: PathBuf,
    pub sha256: String,
}

/// Runtime operations required by the recursive ILP runner.
pub trait IlpBackend: Sync {
    fn build_formulation(
        &self,
        adjacency: &[Vec<usize>],
        pop: &[i64],
        k: usize,
        pop_tolerance: f64,
    ) -> IlpFormulation;

    fn solve(
        &self,
        formulation: &IlpFormulation,
        adjacency: &[Vec<usize>],
        pop: &[i64],
        k: usize,
        pop_tolerance: f64,
        solver: IlpSolver,
        optimality_gap: f64,
    ) -> IlpResult;

    fn master_lp_string(
        &self,
        adjacency: &[Vec<usize>],
        pop: &[i64],
        k: usize,
        pop_tolerance: f64,
    ) -> Result<String, String>;

    fn verify_model_artifact_for_report(
        &self,
        path: &Path,
    ) -> Result<VerifiedModelArtifact, String>;
}
