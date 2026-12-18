//! Portable ReCom inputs passed from recursive bisection to its sampler.

pub struct RecomPercentileRequest {
    pub adjacency: Vec<Vec<u32>>,
    pub population: Vec<i64>,
    pub initial_assignment: Vec<u32>,
    pub target_populations: Option<[f64; 2]>,
    pub tolerance: f64,
    pub seed: u64,
    pub steps: usize,
    pub percentile: f64,
}

pub type RecomPercentileSampler = fn(RecomPercentileRequest) -> Vec<u32>;

#[derive(Clone, Copy)]
pub struct RecomSearch {
    pub percentile: f64,
    pub steps: usize,
    pub sampler: RecomPercentileSampler,
}
