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
At that revision the public laboratory route returned HTTP 404. The Vermont
walkthrough and its data acquisition remain separate exercises.

## Research discovery

Guide: https://giodl73-repo.github.io/BISECT/

| Requirement | Fixture and steps | Expected outcome |
| --- | --- | --- |
| Find evidence | Open the research homepage at mobile width. Search for nationwide block verification in your own words and open the verifier bundle. | The bundle appears in the first three hits. Its source identifies what population and connectivity checks establish. |
| Recover from an empty search | Search for the Vermont 2020 walkthrough and select Rhode Island. Clear the query and filters. | The incompatible state produces an empty result. Clearing restores the browseable catalog. |
| Inspect a saved experiment | Open the laboratory, find the Rhode Island pilot rows, and download the CSV. | The pilot shows all 32 saved state-structure results and the CSV preserves the published fields. |
| Find and distinguish papers | Browse papers, search for U.21, then search for prison gerrymandering. | U.21 ranks first and links its PDF with the index's evidence note. D.6 and N.1 both appear with visible paper codes. |

The [browser capture](scripts/web/check_research_browser.mjs) opens a staged
site below `/BISECT/`, exercises the keyboard and mobile layout, and
records the displayed results for the [reader questions](web/research/search-plan.json).
The [Pages workflow](.github/workflows/lab-pages.yml) runs CHARTER SEARCH on
that capture and retains both the raw observations and report with the tested
revision. The browser task also checks the CSV download and the catalog
available when JavaScript is disabled.

Open evidence: Have an independent reader find the national bundle, open
the source, and describe what it establishes. Record their wording, first
useful click, and any friction.
