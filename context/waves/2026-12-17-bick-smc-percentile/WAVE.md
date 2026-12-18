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
