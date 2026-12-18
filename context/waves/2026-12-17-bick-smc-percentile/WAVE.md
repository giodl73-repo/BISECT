# SMC percentile ownership

At BISECT 87dcf3cf, move the percentile selection and evidence code from the
runner to bisect-smc, which owns the sampler and its result. The native CLI
and browser WASM engine now call that owner directly. Keep the runner's public
SMC functions as re-exports for Rust callers; this compatibility path still
accounts for the runner-to-SMC dependency in BICK.

The ranking, seed derivation, evidence fields, and edge-cut calculation retain
their behavior. Sampler tests moved to the owner and command-name parsing
remains tested in the runner. The locked library suites passed 336 tests with
13 ignored. Locked native CLI and wasm32 browser build checks passed.

## Retire the runner forwarding imports

On BISECT base cc596ac1, the CLI and browser already import the sampler
entry points from bisect-smc. Rust callers of the removed runner
exports should import run_smc_percentile and
run_smc_percentile_with_evidence from bisect_smc::percentile.

The locked offline runner and sampler library suites passed 336 tests
with 13 ignored. BICK no longer reports runner to SMC. Six other
blocking dependencies remain. Native CLI and browser compile checks
are running locally.
