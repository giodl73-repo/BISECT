# BISECT CLI entry points

With the shared data migration at a500e1bc, bisect-cli has no production
workspace dependents. The web command compatibility tests still use the
real CLI parser as a development dependency. Declare binary roles for
bisect-cli and the RCOUNT, RHIST and RPLAN command-line entry points.

BICK reported no disallowed normal edges to or from these packages.
Locked offline Cargo checks passed for all four binary packages.

## ILP solve report contract

On BISECT base 44f0ceb3, the ILP contract owns the solve report,
formulation and solver result records, certificate metadata, and JSON
serialization. Runner report code uses the contract directly. Existing
bisect-ilp imports remain available. The ILP implementation retains the
solver, model export, and file verification.

Locked offline ILP and runner library suites passed 396 tests with 12
ignored. The locked native CLI and wasm32 compile checks passed.
BICK reports zero internal dependencies for the contract and six
blocking edges overall. The runner continues to call the ILP implementation
for solver and model operations.
