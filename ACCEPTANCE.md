# BISECT acceptance

The [RCOUNT package examples](docs/examples/rcount-golden-packages/) and
[static laboratory guide](docs/guides/precomputed-laboratory.md) provide
local exercises for reproducible inspection.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Verify the bundled summary-basic package from the repository root. | Count reconciliation and source hash verification pass. | The native CLI exited 0 and reported a passing source hash check. |
| One failure and recovery | Verify the tampered-source package, then retry summary-basic. | A changed source yields a failing hash check. The valid package still passes. | The tampered package exited 1 with a failing source hash check. Repeating the valid package exited 0. |
| Saved-map delivery | Run the static laboratory tests. | The saved map preserves GEOIDs, refuses a different seed or corrupted assets, and disallows remote mutation. | All four tests passed. |

Reproduce the native and saved-map checks locally:

    cargo run --locked -p rcount-cli -- verify docs/examples/rcount-golden-packages/summary-basic --format json
    cargo run --locked -p rcount-cli -- verify docs/examples/rcount-golden-packages/tampered-source --format json
    node --test web/lab/static.test.mjs

Tested revision: `28a6a6f70ebe4819e0e3fcdce54b9c6d9e203227` with the source
fixture checkout attributes in this change.
Reviewer and review date: Automated portfolio verification, December 2026.
Environment: Windows with Cargo and Node.js.
Decision and open evidence: The local package and saved-map checks passed.
The public laboratory route returned HTTP 404 during this check. The
Vermont walkthrough and its data acquisition remain separate exercises.
