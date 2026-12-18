# BISECT adjacency interchange contract

On BISECT base 436b5f18, bisect-adjacency owns the adjacency graph and
RADJ v2/v3 codec. The data crate builds graphs from geometry and keeps the
original public imports. The runner uses the contract directly for loading
and constructing graph values. BICK confirms the runner-to-data edge
is gone and the new contract has no internal normal dependencies.

Locked offline library tests with the pure Rust engine passed (426 passed
and 13 ignored). With default features, the runner suite passed 295 tests,
ignored 13, and failed the advanced GeoSection tuning test at its pure
Rust engine guard.
