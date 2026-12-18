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
