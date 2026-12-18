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

## ILP runtime contract

On base 6dc3cace, the CLI supplies the standard ILP backend to the
runner's solve and audit entry points. It uses the existing solver,
LP exporter, and model artifact verifier. Rust callers of those runner
entry points now supply an ILP backend. The CLI's arguments and report
records stay compatible.

The runner uses bisect-ilp only as a development dependency. BICK no
longer reports the production ILP edge and reports five blockers on
this stack. Locked offline library suites passed 396 tests with 12
ignored. Native CLI test compilation and the wasm32 check passed.

## Combined BICK enforcement

The integration candidate combines the RCOUNT ledger validation, SMC
forwarding removal, ILP contracts and Ensemble contracts on BISECT main
8394b0f3. The runner manifest resolution keeps both contracts and
retains the implementation crates as development dependencies for tests.

BICK enforcement passed with zero blockers, 105 normal workspace edges
and a longest chain of four packages. The locked offline targeted
suites passed 700 tests with 21 ignored. Native CLI test compilation
and the wasm32 compile check passed. Hosted integration checks are pending.
