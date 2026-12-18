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

/// One portable burst. Initialization, endpoint ranking, and burst seed derivation
/// belong to the caller. The sampler owns the chain and its random draws.
pub struct BurstRequest {
    pub adjacency: Vec<Vec<u32>>,
    pub population: Vec<i64>,
    pub initial_assignment: Vec<u32>,
    pub districts: u32,
    pub tolerance: f64,
    pub seed: u64,
    pub steps: usize,
}

/// Return one district ID per input vertex, in the original vertex order.
pub type BurstSampler = fn(BurstRequest) -> Vec<u32>;

/// ReCom state kept across fine/coarse transitions in multiscale search.
pub trait MultiscaleChain {
    fn assignment(&self) -> &[u32];
    fn set_assignment(&mut self, assignment: Vec<u32>);
    fn advance(&mut self, rng: &mut impl rand::Rng, portable: bool);
}

pub type MultiscaleChainFactory<Chain> = fn(Vec<Vec<u32>>, Vec<i64>, Vec<u32>, u32, f64) -> Chain;

/// A chain driven by independent portable forward and reverse random streams.
pub trait PairedChain {
    type Step;

    fn assignment(&self) -> &[u32];
    fn advance<R: rand::Rng>(&mut self, forward: &mut R, reverse: &mut R) -> Self::Step;
}

pub type PairedChainFactory<Chain> = fn(Vec<Vec<u32>>, Vec<i64>, Vec<u32>, u32, f64) -> Chain;
pub type VraChainFactory<Chain> =
    fn(Vec<Vec<u32>>, Vec<i64>, Vec<u32>, u32, f64, Vec<f64>, f64) -> Chain;

pub struct VraCounters {
    pub proposals: u64,
    pub accepted_moves: u64,
    pub mh_rejections: u64,
    pub minority_rejections: u64,
}

pub trait VraChain: PairedChain<Step = Option<usize>> {
    fn counters(&self) -> VraCounters;
}

pub struct ParallelTemperingRequest {
    pub adjacency: Vec<Vec<u32>>,
    pub population: Vec<i64>,
    pub initial_assignment: Vec<u32>,
    pub districts: u32,
    pub cold_tolerance: f64,
    pub hot_tolerance: f64,
    pub replicas: usize,
    pub swap_interval: usize,
    pub seed: u64,
    pub steps: usize,
    pub percentile: f64,
}

pub type ParallelTemperingSampler = fn(ParallelTemperingRequest) -> Vec<u32>;
