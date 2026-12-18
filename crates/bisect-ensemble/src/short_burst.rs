//! Portable chain execution for short-burst search.

use crate::forest_recom::ForestRecomChain;
use crate::merge_split::MergeSplitChain;
use crate::recom::RecomChain;
use bisect_ensemble_contract::BurstRequest;
use rand::SeedableRng;
use rand_chacha::ChaCha12Rng;
use sha2::{Digest, Sha256};

pub fn sample_recom_burst(request: BurstRequest) -> Vec<u32> {
    let mut chain = RecomChain::new(
        request.adjacency,
        request.population,
        request.initial_assignment,
        request.districts,
        request.tolerance,
    );
    let mut rng = ChaCha12Rng::seed_from_u64(request.seed);
    for _ in 0..request.steps {
        chain.step_portable(&mut rng);
    }
    chain.assignment
}

pub fn sample_forest_burst(request: BurstRequest) -> Vec<u32> {
    let mut chain = ForestRecomChain::new(
        request.adjacency,
        request.population,
        request.initial_assignment,
        request.districts,
        request.tolerance,
    );
    for step in 0..request.steps {
        let (mut forward, mut reverse) = step_rngs(step as u32, request.seed);
        chain.step_portable(&mut forward, &mut reverse);
    }
    chain.assignment
}

pub fn sample_merge_split_burst(request: BurstRequest) -> Vec<u32> {
    let mut chain = MergeSplitChain::new(
        request.adjacency,
        request.population,
        request.initial_assignment,
        request.districts,
        request.tolerance,
    );
    for step in 0..request.steps {
        let (mut forward, mut reverse) = step_rngs(step as u32, request.seed);
        chain.step_portable(&mut forward, &mut reverse);
    }
    chain.assignment
}

fn step_rngs(step: u32, burst_seed: u64) -> (ChaCha12Rng, ChaCha12Rng) {
    let seeded = |domain: &[u8]| {
        let mut hasher = Sha256::new();
        hasher.update(domain);
        hasher.update(step.to_le_bytes());
        hasher.update(b"_");
        hasher.update(burst_seed.to_le_bytes());
        let digest = hasher.finalize();
        ChaCha12Rng::seed_from_u64(u64::from_le_bytes(digest[..8].try_into().unwrap()))
    };

    (seeded(b"SBF_FWD_"), seeded(b"SBF_REV_"))
}
