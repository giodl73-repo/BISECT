# BISECT ensemble example dependency

At 64fed16d, real_trace was the only ensemble target importing bisect-data.
It now reads the adjacency graph through bisect-adjacency, declared as an
example-only development dependency. BICK drops one normal dependency
edge and the longest chain falls from six to five packages.

The locked real_trace example check passed on Windows. All 139 active
ensemble tests passed. Git attributes now reproduce the line endings
expected by the fixture manifests. A fresh index checkout with
core.autocrlf=false matched every referenced hash in all three packages.

## Portable ReCom percentile selection

On BISECT base 44f0ceb3, the Ensemble implementation selects the
portable ReCom percentile from accepted plans and the initial METIS
assignment. The runner continues to initialize the chain and provide
the seeded RNG. Edge-cut ordering, tie stability, and percentile rank
selection are preserved.

The locked offline runner slice passed 14 tests and the Ensemble library
suite passed 107 tests. BICK still reports the Ensemble runtime
dependency while the runner constructs and drives the other chains.

## Portable ReCom sampler contract

On base 3bcbf42f, the CLI and WASM entry points choose Ensemble's
portable ReCom sampler for the recursive percentile mode. The runner
passes the local graph, initial assignment, seat targets and seed through
the contract. Ensemble owns chain construction and the seeded draws.
Rust callers of the runner percentile entry points now supply a sampler
or the configured ReCom search.

The contract has zero internal dependencies. The runner still constructs
chains directly for other sampler modes. Locked offline checks passed
14 runner tests, 107 Ensemble tests, and native CLI and WASM compilation.

## Short-burst sampler contract

On base bbe1d8cb, the CLI and WASM entry points select the ReCom, forest
ReCom, or merge-split burst sampler. The runner retains initial
partitioning, burst seed derivation and endpoint ranking. Ensemble
owns chain construction, portable RNG draws and endpoint sampling.
The original per-step seed domains are preserved. Rust callers now
supply the sampler for each short-burst entry point.

Locked offline validation passed 17 short-burst tests with two ignored.
The locked native CLI test build and WASM compile check passed. The
runner still has a direct Ensemble dependency for the other sampler modes.

## Multiscale ReCom chain contract

On base d4b441be, the CLI and WASM entry points supply Ensemble's
ReCom chain factory to standard and adaptive multiscale search. The
runner still owns fine/coarse transitions and its selected RNG. The
contract keeps chain calls statically dispatched. Rust callers now
supply the chain factory.

Locked offline validation passed 15 multiscale tests and 107 Ensemble
tests, plus CLI test compilation and the WASM check. BICK now points
to forest_recom.rs and merge_split.rs for the remaining Ensemble edge.

## Ensemble chain composition

On base 986c36f5, the CLI and WASM supply the forest ReCom, merge-split,
VRA ReCom and parallel tempering implementations. The runner still
owns initialization, endpoint acceptance and ranking, and VRA report
composition. Ensemble retains chain rules and the tempering RNG schedule.
Rust callers of these runner entry points now supply the sampler or
chain factory.

BICK no longer reports a runner-to-Ensemble production dependency.
The runner and Ensemble passed 397 locked offline library tests with
12 ignored. CLI test compilation and the wasm32 check passed.
