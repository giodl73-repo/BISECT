# Pipeline Pitfalls

Structural vulnerabilities in multi-script pipeline chains. The root pattern: a flag or intent expressed at one level of the chain silently fails to reach the level where it matters.

---

## PP-01: Subprocess flag inheritance gap

**Pattern:** A flag registered and honored at level N of a pipeline chain is silently ignored at level N+1 because each subprocess starts with a fresh argument namespace. Child script defaults override parent intent. The system appears to accept the flag (no error) but produces output as if it weren't set.

**Domain:** Any system with a chain of subprocess calls where configuration flows from outer to inner scripts. The longer the chain, the more opportunities for a flag to be dropped. Flags registered in the outermost script must be explicitly passed at every subprocess boundary — they do not propagate automatically.

**Why it's hard to catch:** The bug is invisible at the call site. The parent passes the flag correctly; the child simply never receives it. Only end-to-end testing or chain-completeness auditing reveals the gap.

**Structural solution:** Chain completeness table — for every flag registered in the outermost script, trace its explicit pass-through at every subprocess boundary. Any gap in the table is a bug. `review-pipeline` skill automates this audit.

**Status:** SOLVED for `--version`, `--skip-political`, `--skip-demographic`, `--election-year`
**Proved by:** Flags explicitly traced through `run_complete → run_states_parallel → process_single_state → run_state_redistricting`
**Test:** `tests/unit/test_pipeline_flag_propagation.py` — all 15 tests

---

## PP-02: Force-rerun requires two independent mechanisms to both fire

**Pattern:** A "force re-run" operation requires clearing a completion marker AND passing a reset flag to the execution script. If either mechanism fires without the other, the system appears to re-run (clears the marker, says it's reprocessing) but actually uses stale outputs (execution script skips because output file exists).

**Domain:** Any pipeline with both (a) a completion tracking system (marker files) and (b) an execution-level skip check (output file existence). These are independent safeguards that must both be bypassed for a true force re-run. They were designed separately and their interaction was not specified.

**Why it's hard to catch:** The force-rerun appears to work — states cycle through the pipeline visibly. Only inspecting the output file timestamps reveals they weren't regenerated.

**Structural solution:** The force-rerun flag must propagate all the way to the execution-level skip check. `--reprocess` at the outer level becomes `--reset` at the inner level (deletes output files before checking). The two mechanisms are explicitly linked.

**Status:** SOLVED
**Proved by:** `--reprocess` now appends `--reset` to redistricting flags in process_single_state.py
**Test:** `tests/unit/test_pipeline_flag_propagation.py::TestReprocessPropagation`

---

## PP-03: Conditional step with inversion gap

**Pattern:** An optional analysis step is conditioned on a flag (`run_analysis=True`). The flag has an "enable" path (explicitly set True) and a "disable" path (explicitly set False). But only one path is propagated through the subprocess chain — the disable path is dropped. Result: the step always runs even when the flag says it shouldn't.

**Domain:** Any pipeline where an optional step can be skipped via a flag, and that flag must traverse subprocess boundaries. The inversion (False / skip) is harder to propagate than the assertion (True / run) because conditional logic at each boundary tends to only check for True.

**Why it's hard to catch:** Positive paths are usually what tests and examples
exercise, while explicit disable paths look like absence of work. The missing
flag propagation is only visible when a downstream process does work that the
outer command already said to skip.

**Structural solution:** Propagate the disable case explicitly: `if not args.run_analysis: cmd.append('--skip-analysis')`. Child scripts must also register the disable flag (`--skip-analysis` sets `run_analysis=False`). The default in child scripts must be False — explicit enable required, not implicit.

**Status:** SOLVED for `--skip-analysis`, `--skip-political`, `--skip-demographic`
**Proved by:** `run_states_parallel.py` defaults `run_analysis=False`; all three skip flags propagated
**Test:** `tests/unit/test_pipeline_flag_propagation.py::TestSkipFlags`

---

## PP-04: Cross-language subprocess environment locality

**Pattern:** A compiled binary spawns a subprocess using a short command name (e.g., `python`). The OS resolves that name against the spawning process's PATH, which differs from the environment the test runner or user expects. The subprocess finds a different interpreter — with different packages, different version, different behaviour — and fails with a package import error or silently produces wrong output.

**Domain:** Any system where a compiled binary (Rust, Go, C++) invokes a scripted runtime (Python, Node, Ruby) via subprocess. The binary's PATH is set at launch time, often from a system shell profile, not from the virtual environment the developer is working in.

**Why it's hard to catch:** The binary works when launched from the terminal (where the developer's shell profile sets PATH correctly). It fails in CI, tests, or when launched programmatically — where PATH comes from the test runner, not the developer's profile.

**Structural solution:** Never use a short command name for a language runtime in a compiled binary. Accept the executable path via an environment variable (`BISECT_PYTHON`, `BISECT_NODE`) that the caller must set explicitly. Document this requirement in the binary's `--help` output.

**Status:** SOLVED for Python subprocess calls in bisect-cli
**Proved by:** BISECT_PYTHON env var used in adjacency_loader.rs and runner.rs; acceptance tests set it to sys.executable
**Test:** `tests/acceptance/test_pipeline_acceptance.py::TestRustCLIAcceptance` — fixtures pass BISECT_PYTHON=sys.executable

---

## PP-05: Dual-purpose path parameter creates read/write coupling

**Pattern:** A single path parameter controls both where outputs are written and where input data is read from. In production, these are the same directory tree, so no coupling is visible. In tests or non-standard deployments where inputs and outputs live in different locations, the system either fails to find inputs or writes outputs into the input directory.

**Domain:** Any pipeline with an `--output-dir` parameter that is also used to locate data (adjacency graphs, demographics, configurations) that predates the current run. The parameter name implies "where to write" but the implementation also uses it as "where to read".

**Why it's hard to catch:** All existing tests and documentation assume inputs and outputs share a root directory. The coupling is never visible until someone needs to read from a read-only data store or write to a separate location.

**Structural solution:** Separate read paths from write paths explicitly. Output data goes to `--output-dir`. Input data (adjacency graphs, TIGER files, demographics) is looked up from `outputs/{version}/` or a separate `--data-dir` parameter that defaults to the version root. The two paths are always independent.

**Status:** SOLVED in bisect-cli runner.rs
**Proved by:** Adjacency path uses `outputs/{version}/data/` independently of output_dir
**Test:** `tests/acceptance/test_pipeline_acceptance.py::TestRustCLIAcceptance` — tmp dir as output-dir, V3 as adjacency source

---

## PP-06: Parallel task failure invisibility via silent filter

**Pattern:** When parallel tasks are collected with a filter-and-map pattern (`filter_map(.ok()?)` or equivalent), failures are silently discarded. The caller receives an empty or partial result with no indication of what failed. Downstream code that assumes complete results then produces wrong output (e.g., "0/1437 tracts assigned") with no connection to the actual failure.

**Domain:** Any parallel computation (Rayon, async, thread pool) that maps over items and collects results. The ergonomic choice `filter_map` makes partial failure the default path — a single task error quietly removes that item from the result set.

**Why it's hard to catch:** The system doesn't crash. It produces output (an empty or short result), and the error manifests far downstream: "0 tracts assigned" appears to be a bisection bug, not a METIS error. The actual failure message is lost.

**Structural solution:** Use `map(|item| ... .map_err(...)?).collect::<Result<Vec<_>, _>>()?` in parallel contexts. First failure aborts the collection and returns the error. If partial success is acceptable, collect errors explicitly into a separate channel that is always inspected.

**Status:** SOLVED in bisection_runner.rs
**Proved by:** run_all_splits uses .map().collect::<Result>()? — first METIS error propagates immediately
**Test:** `tests/acceptance/test_pipeline_acceptance.py::TestRustCLIAcceptance::test_al_rust_mm_count` — would show "bisection failed: depth N node '...': <gpmetis error>" instead of silent empty result

---

## PP-07: External tool parameter unit mismatch at boundary

**Pattern:** A parameter stored internally in one unit or format is passed to an external tool that expects a different unit or format. The external tool silently accepts the wrong value and produces subtly wrong output. The symptom (e.g., population imbalance) looks like an algorithm failure, not a parameter error.

**Domain:** Any system that drives an external binary (METIS, GDAL, ffmpeg) whose parameter conventions differ from the calling system's conventions. The mismatch is invisible in the code (both look like "ufactor") and only manifests in output quality.

**Why it's hard to catch:** The external tool accepts the value without error. Its output is plausible — wrong values still partition the graph, just with looser or tighter balance than intended. The test that catches it (population balance check) is far from the conversion point.

**Structural solution:** Create a typed wrapper at every external tool call boundary that performs the conversion explicitly and documents it. The wrapper's function name encodes the output unit: `ufactor_for_metis(depth: usize) -> f64` makes the conversion and destination explicit. Unit tests verify the wrapper for known input/output pairs.

**Status:** SOLVED in bisection_runner.rs
**Proved by:** ufactor_for_depth() returns decimal (1.001..1.005); acceptance tests confirm pop balance <=0.5%
**Test:** `tests/acceptance/test_pipeline_acceptance.py::TestRustCLIAcceptance::test_al_rust_population_balance`

---

## PP-08: URL Filename Extraction Without Query Parameter Stripping

**Pattern:** A local file path is derived from a URL by taking the last path segment (`url.split('/').last()`). If the URL contains query parameters (e.g., `?format=zip&version=2020`), the "filename" includes the query string, producing invalid filesystem paths on Windows (`?` is forbidden) and confusing path construction on all systems.

**Domain:** Any system that downloads files from URLs and stores them locally by inferring the filename from the URL. This appears whenever REST APIs use query parameters to specify format or version, which is common in government data portals.

**Why it's hard to catch:** During development, URLs are clean (census.gov TIGER URLs have no query params). The bug only surfaces when the URL format changes, when using mirrors, or when query-parameterised redirect URLs are followed.

**Structural solution:** Always strip query parameters before extracting filename:
```rust
let raw = url.split('/').last().unwrap_or("file.zip");
let filename = raw.split('?').next().unwrap_or(raw);
```

**Status:** SOLVED in fetch.rs
**Proved by:** URL stripping applied to all filename derivations in build_fetch_list
**Test:** Add test: URL `http://example.com/tl_2020_50_tract.zip?token=abc` → filename `tl_2020_50_tract.zip`

---

## PP-09: In-Memory Download Buffer OOM for Variable-Size Files

**Pattern:** A download function loads the entire response body into RAM before writing to disk. The comment documents the expected size ("typically 1-5MB") based on known examples. When a different data source (or a larger state) produces a 50-100MB file, the system OOMs with a generic error unrelated to the real cause (insufficient memory).

**Domain:** Any system that uses `response.bytes()` or equivalent to download files that vary significantly in size by state/entity. Government datasets are particularly prone: California's redistricting files are ~50-80× larger than Vermont's.

**Why it's hard to catch:** The system works correctly for small states (VT, RI, DE) during development and testing. The bug only manifests for large states (CA, TX, NY) or when disk quota is abundant but RAM is not.

**Structural solution:** Always stream downloads to a temp file regardless of expected size:
```rust
let mut out = std::fs::File::create(&tmp_zip)?;
std::io::copy(&mut response, &mut out)?;
```
Then extract from the temp file. The system's I/O subsystem handles large transfers without buffering.

**Status:** SOLVED in fetch.rs::download_and_extract_zip
**Proved by:** Streaming via std::io::copy to TempDir before zip extraction
**Test:** OPEN — no test with >50MB response; add test_download_large_zip

---

## PP-10: Silent State Omission on Invalid Year Parameter

**Pattern:** A lookup function filters a collection by a year key and returns only matching entries. If no entries match (e.g., the year "2030" or a typo "202a"), the function returns an empty collection with no error. The caller receives an empty list and may produce zero output with zero error messages, making the bug invisible.

**Domain:** Any system where a key parameter (year, version, region) is used to filter a collection, and the "no matches" result is indistinguishable from "valid but empty." Pipeline orchestrators are particularly vulnerable because they treat empty state lists as "nothing to do" rather than "invalid input."

**Why it's hard to catch:** An empty collection is a valid shape for many
filters, so the pipeline can exit quietly with zero work and zero failures.
Without a separate allowlist check, reviewers cannot tell whether "nothing to
do" means valid empty scope or invalid input.

**Structural solution:** Validate the key parameter against an allowlist before filtering. Return `Err` for unknown values:
```rust
if !["2020", "2010", "2000"].contains(&year) {
    return Err(format!("unsupported year '{year}' — valid: 2020, 2010, 2000"));
}
```

**Status:** SOLVED in runner.rs::load_all_states
**Proved by:** Explicit year allowlist check before manifest lookup
**Test:** Add test: `load_all_states("2030")` returns Err, not empty Vec

## PP-11: Compile-time asset path resolution mismatch in workspace builds

**Pattern:** A `include_bytes!("../assets/file")` path resolves relative to the source file, but when cargo builds from a workspace root, the CWD differs from the crate root. The macro resolves from the manifest directory, not the CWD — but the exact behavior depends on how cargo sets up the build environment. Files that appear to be sibling directories (`../assets/`) may resolve to nonexistent paths.

**Domain:** Any Rust workspace with embedded binary assets (fonts, icons, data files). Arises because `include_bytes!` resolves relative to the *source file*, not the CWD or crate manifest, but workspace vs. crate-local builds can expose this differently.

**Why it's hard to catch:** The path looks correct in isolation. It only fails when building from the workspace root vs. the crate root. No compile-time error until the macro can't find the file.

**Structural solution:** Place embedded assets in the same directory as the source file that includes them (`src/font_embed.ttf` next to `src/renderer.rs`), not in a sibling directory. Alternatively, use `concat!(env!("CARGO_MANIFEST_DIR"), "/assets/file")` inside a `build.rs` to generate an absolute path.

**Status:** SOLVED
**Proved by:** Font file moved to `BISECT/crates/bisect-map/src/font_embed.ttf` — `include_bytes!("font_embed.ttf")` works from any workspace build context
**Test:** `cargo build --release --manifest-path Cargo.toml` succeeds

## PP-12: WKB decode API surface mismatch across geospatial crate ecosystem

**Pattern:** Multiple Rust crates in the geo ecosystem provide WKB encoding/decoding with subtly different APIs and `geo-types` version pins. Calling the wrong API (`WkbReader` which doesn't exist, or `Wkb(bytes).to_geo()` through a private module path) produces compile errors. Adding a secondary WKB crate alongside `geo` risks `geo-types` version conflicts that cause type incompatibility at runtime.

**Domain:** Any Rust system using the GeoRust ecosystem (geo, geo-types, geozero). Arises because the ecosystem has multiple competing WKB crates with overlapping functionality.

**Why it's hard to catch:** The correct API (`geo_types::Geometry::from_wkb(&mut cursor, WkbDialect::Wkb)` via the `FromWkb` trait) is not obvious from crate documentation. Wrong calls compile only after adding the right imports, making the error appear to be an import issue rather than an API surface issue.

**Structural solution:** Use `geozero` as the single WKB bridge — it is already a transitive dependency of `geo` and guarantees type compatibility. Import via `use geozero::wkb::{FromWkb, WkbDialect}` and call `geo_types::Geometry::from_wkb(...)`. Never add a second WKB crate.

**Status:** SOLVED
**Proved by:** `dissolve.rs::wkb_to_geometry()` uses `geozero::wkb::FromWkb` — all WKB tests pass including MultiPolygon island tract case
**Test:** `bisect-map::dissolve::tests::test_wkb_decode_known_unit_square`, `test_wkb_multipolygon_does_not_panic`

## PP-13: Integer parameter truncation at subprocess boundary

**Pattern:** A system passes a numeric parameter to an external tool via a command-line string. The external tool uses integer parsing (`atoi()`) internally, which silently truncates any decimal part. The calling system computes the parameter as a float and formats it as a float string, assuming the tool receives the float value. Both sides behave correctly individually; the mismatch only appears at the boundary, and no error is raised — the tool accepts the (truncated) integer silently.

**Domain:** Any system that invokes external tools via command-line strings where the tool's parameter parsing is stricter than the calling language's default numeric formatting. Common in scientific computing where the external tool (METIS, BLAS, etc.) is written in C and uses `atoi`/`strtol` for performance. Arises because the calling code and the tool documentation may describe the parameter in compatible terms (e.g., both say "ufactor controls balance") without clarifying the type contract.

**Why it's hard to catch:** The external tool accepts the malformed value without error. Behavior changes only quantitatively, not qualitatively — partitions are still produced, just with different (usually tighter) balance tolerance than intended. At small district counts (10 congressional districts), the difference between ufactor=1 and ufactor=5 is invisible because METIS achieves balance easily either way. The error only manifests at large district counts (98 state house) where the tighter-than-intended tolerance becomes impossible to satisfy.

**Structural solution:** Explicitly convert parameters to the type expected by the external tool before formatting as a string. For integer tools, round to integer and document the conversion formula at the call site. Add a unit test that calls the conversion function and asserts the output type and expected value for known inputs. The test must use the same conversion path as the production code.

**Status:** SOLVED
**Proved by:** gpmetis receives `-ufactor=50` (integer) instead of `-ufactor=1.0500` (float that atoi truncates to 1). FL 120HD now passes balance check.
**Test:** `bisect-cli::bisection_runner::tests::test_ufactor_wasnt_silently_truncated_regression`, `test_ufactor_integer_conversion_5_pct`

---

## PP-14: Metadata Resolution Split — dual sources for plan parameters

**Pattern:** A command that operates on an existing plan (analyze, report, compare) resolves plan metadata (num_districts, chamber, balance_tolerance) from a global lookup table rather than the plan's own manifest. The global table only knows about the primary chamber (e.g., congressional: WA=10), so any plan run with a non-primary chamber (WA house=98, WA senate=49, IE parliamentary=43) silently receives wrong metadata. The plan was created correctly; the error is entirely in the post-creation command.

**Domain:** Any CLI tool that has both (a) a "create" phase that writes metadata to disk and (b) an "operate" phase that re-derives metadata from a global registry. Arises because the global registry is added for the create phase and then accidentally used in the operate phase. The two phases feel symmetric but have different correct information sources.

**Why it's hard to catch:** The bug produces plausible output — analysis files are written, balance checks run — but with wrong district counts. A WA house plan analyzed as 10 districts shows 10 districts with near-zero deviation (each district is very large) and reports "balance OK" trivially. Without knowing the plan should have 98 districts, the output looks valid. Only comparing district counts between manifest.json and analysis summary reveals the mismatch.

**Structural solution:** Introduce `PlanContext` — a typed wrapper that loads all plan metadata exclusively from `{plan_dir}/manifest.json`. All Class B commands (analyze, report, compare, verify, map) must construct a `PlanContext` at entry and use only its methods. Prohibit `load_all_states()` and `LocationRegistry` calls for plan-level metadata in Class B commands. Enforce via code review: any PR touching a Class B command that adds a `load_all_states()` call is a bug.

**Status:** SOLVED
**Proved by:** `bisect-cli::plan_context::PlanContext::from_label()` loads manifest directly. `analyze.rs` uses PlanContext for `num_districts`. WA house 98D: `analyze` now produces summary with 98 districts, balance_valid=true, max_deviation=0%.
**Test:** `bisect-cli::integration_pipeline_tests::test_plan_context_wa_house_98_not_congressional_10`

---

## PP-15: Entry-point switching without PATH pre-flight check

**Pattern:** A canonical command's underlying implementation is changed (e.g., script path → binary path) by editing a wrapper file. The user's invocation syntax stays the same, so the cutover appears transparent. But the new backing tool may not be installed or on PATH on every machine where the wrapper runs. Failure manifests as silent confusion ("command not found" yesterday-it-worked) without informing the user that the wiring changed.

**Domain:** Any system where doskey aliases, batch wrappers, shell aliases, or `npm run` scripts route a stable user-facing command name to a backing implementation, and the backing implementation can change between machines, environments, or release tags.

**Why it's hard to catch:** Pre-cutover the invocation works (old script). Post-cutover the invocation fails on any machine that doesn't have the new binary, with no hint that the wiring changed. Developers see "command not found" or worse, an unrelated tool with the same name resolved against PATH. Bisecting the failure points at the user's environment, not the cutover commit.

**Structural solution:** Pre-flight check at shell-init time. The setup file that creates the wrappers (`setup_env.bat` or equivalent) verifies the backing binary is on PATH and prints a clear, named warning if not — naming the binary, the cutover, and where to install it. The check runs before any wrapper is created, so users see the warning when they source the env, not when they first try to run.

**Status:** SOLVED
**Proved by:** `setup_env.bat` PATH preflight (Plan 01 entry-point cutover, Task 3.2)
**Test:** Sourcing `setup_env.bat` without `BISECT` on PATH prints a named warning; sourcing with `BISECT` on PATH prints no warning.

---

## PP-16: Incremental deletion commits create brittle rollback dependencies

**Pattern:** A multi-step deletion or refactor plan is structured as N separate commits, with the implicit promise of granular rollback ("if Task 4 breaks, just `git revert <hash>`"). But each commit may depend on earlier commits' state. Reverting commit M alone may produce a clean revert (no merge conflict) while leaving the codebase in an invalid intermediate state, because later commits already adapted to the deletion that's now being undone.

**Domain:** Any large refactor, migration, or deletion executed as multiple sequential commits where developers assume single-commit revert is safe. Most acute when deletion plans span weeks and intermediate work merges in between commits in the plan.

**Why it's hard to catch:** `git revert` succeeds without conflict — Git's view of "clean revert" is purely textual. The resulting tree may not compile or pass tests because intermediate work has accrued that depended on the deleted state. Tests fail with confusing errors that point at the intermediate work rather than the revert.

**Structural solution:** Every multi-commit plan includes a "Rollback Plan" section that specifies dependency-aware ordering. Single-commit revert is forbidden once any downstream work has merged; rollback then requires reverting in reverse order, in groups, with verification between each group. The plan document itself records which commits depend on which, making the dependency graph explicit and reviewable.

**Status:** SOLVED
**Proved by:** Plan 02 (Python archive + deletion) Rollback Plan section enumerating the dependency-aware procedure.
**Test:** N/A — procedural pitfall. The proof is the existence of the rollback procedure as a reviewable artifact in every multi-commit plan.

---

## PP-17: Sensitive-asset commit prevention via manual reminder, not structural enforcement

**Pattern:** A repository references sensitive or licensed assets (legal PDFs, certificates, large data files, third-party binaries) by hash or URL, but the assets themselves must not be committed. `.gitignore` prevents tracking under expected names, but a developer can bypass with `git add -f` or by misnaming the asset. Plan documents that say "do not commit X" rely on the developer reading them under deadline pressure.

**Domain:** Any project that deliberately references-without-committing — legal-citation projects, ML model registries with external storage, regulated data pipelines, projects that keep large binary fixtures out of git history.

**Why it's hard to catch:** A hurried `git add .` or `git add -f` commits the asset. .gitignore catches generic patterns but not renamed copies. Once committed and pushed, removal requires history rewriting, and any downstream consumers of the leaked asset have already pulled it.

**Structural solution:** Pre-commit hook that blocks staging of files matching the sensitive patterns (`*.pdf`, `*.pem`, etc.), requiring an explicit override flag (`--allow-pdf`) to bypass. The override creates an audit trail in the commit message. The hook is installed by the project's setup script so every developer's clone has it without manual configuration.

**Status:** SOLVED
**Proved by:** Pre-commit hook installed by setup_env (Plan 03 Task 1.4) blocks `*.pdf` staging unless `ALLOW_PDF=1` is set in the environment.
**Test:** `git add some.pdf && git commit` is rejected by the hook; `ALLOW_PDF=1 git commit` succeeds, producing an auditable commit.

---

## PP-18: Pulse completion without trace or risk closure

**Pattern:** A wave pulse marks deliverables complete and records validation commands, but does not name the accepted requirements, package boundaries, code-rigor constraints, risk disposition, pitfall/invariant effects, or public/custody impact. The work looks closed locally while VTRACE evidence remains partial.

**Domain:** Any wave/pulse-managed project where pulses predate a formal systems-engineering trace process. The failure is procedural rather than technical: implementation, tests, and docs may all exist, but downstream reviewers cannot tell which mission/spec IDs were satisfied or which risks were accepted.

**Why it's hard to catch:** A pulse can contain real work, passing commands, and
local notes, so it feels complete to the implementer. The missing trace only
appears when another reviewer tries to reuse the result and cannot connect it to
requirements, risks, or accepted boundaries.

**Structural solution:** VTRACE-governed pulses must follow the `context/waves/PHASES.md` closure rules: parent IDs, affected boundaries, validation level, role gates, verification state, risk/pitfall disposition, and public/custody effects are required before closure. Archived pulses are not retroactively rewritten, but future governed pulses cannot close on "implemented" alone.

**Status:** MITIGATED
**Proved by:** WP-007 updated `context/waves/PHASES.md` and VTRACE closure records.
**Test:** First future VTRACE-governed pulse should receive L1 checklist review before being treated as the process pattern.

---

## PP-19: Interrupted admission leaves a canonical-path partial file

**Pattern:** A verified source is copied directly to its canonical destination.
Interruption leaves incomplete bytes there, and a no-overwrite policy then
prevents an ordinary retry. Integrity detection exists; recovery does not.

**Domain:** Data download, archive extraction and derived artifact admission.

**Proposed structural solution:** Stage and verify a unique same-directory file,
then publish with cross-platform no-clobber semantics. Existing valid or unknown
user files must never be replaced. Retrying after interruption must be safe.

**Status:** SOLVED
**Structural solution:** `copy_checked` now stages, verifies and publishes with
no-clobber semantics. Injected interruption leaves no canonical partial file;
racing publication cannot overwrite another writer's destination.
**Test:** `test_data_vault_failures.py::FailureTests::test_interrupted_admission_retries_without_partial_destination`
and `test_racing_publication_never_clobbers` pass.
**Original evidence:** Portable-vault review T1: fault injection left two of eight bytes
at the destination; the next copy was refused. No production data was changed.

## PP-20: Successful exit with an unsatisfied setup or selection contract

**Pattern:** A command prints missing/conflicting resources or silently ignores
requested selectors, but returns success. Callers interpret success as readiness
even though the intended dataset or storage location was not selected.

**Domain:** Portable setup and batch-selection CLI boundaries.

**Proposed structural solution:** Action-specific argument validation, complete
selector validation and a strict readiness result with nonzero exit on missing
or stale links. Any repair must distinguish owned links from real user folders.

**Status:** SOLVED
**Structural solution:** Action-specific parsers reject unused options; full State
validation rejects unknown selections; incomplete links return nonzero and
explicit repair is restricted to tool-owned links.
**Tests:** `test_cli_rejects_inapplicable_options_before_io`,
`test_mixed_unknown_state_rejected`, `test_incomplete_links_exit_nonzero`,
`test_real_link_relocation_and_local_directory_preserved` in
`tests/unit/test_data_vault_failures.py` pass locally.
**Original evidence:** Portable-vault review T2/L1/L3: missing links return 0, a 2010 option
dispatches the 2020 builder, and RI plus an invalid State silently selects RI.

## PP-21: Output identity mistaken for complete execution custody

**Pattern:** A successful admission receipt binds an output and part of its
builder, but omits the wrapper, configuration, invocation or runtime that
actually selected and transformed the inputs. Matching bytes do not identify
all execution dependencies needed for independent reproduction and diagnosis.

**Domain:** Scientific build/admission receipts and portable recovery workflows.

**Proposed structural solution:** A versioned receipt binds the selected input
and catalog hashes, executed source identities, resolved command, environment
and subordinate manifest/log hashes. Validate receipt completeness in tests.

**Status:** SOLVED
**Structural solution:** Versioned v2 admission receipt binds wrapper/helper,
catalog/input/profile identities, command/State, runtime/native dependencies,
thread controls and manifest/report/log hashes. Missing builder evidence prevents
admission; output identity remains checked independently.
**Test:** `test_builder_admission_failures_and_complete_receipt` passes; isolated
Windows venv RI build/replay also passed with the new receipt.
**Original evidence:** Portable-vault review C1/C2: the wrapper's admission receipt has
only status, context hash and historical profile hash; its current State helper
is outside that profile. Canonical output verification still protects identity.

Review: [portable-data-vault roles check](../../signals/roles/check/portable-data-vault-roles-check-2026-09-10.md).

---

## PP-22: Output-gated owner validation can pass without executing

**Pattern:** A CI owner-validation step is conditioned on a planner output. If
the output is missing or incorrectly false, the owner step is skipped and the
job can appear successful without validating the changed owner domain.

**Domain:** Any CI workflow where one planning step emits a boolean used to
gate an owner-native build or test.

**Structural solution:** Derive expected ownership independently from the
base/head changed-path set and fail the planning step unless the planner's
selection exactly matches that independent oracle. Emit the gate output only
after all positive, negative, and mutation controls pass.

**Status:** SOLVED for the Ferris web-docs shadow lane

**Proved by:** `scripts/ci/ferris-validation-domains.mjs` compares actual
`web/docs` path membership with the selected `web-docs-build` entrypoint before
writing `web_docs_selected`.

**Test:** `scenario-web-only`, `scenario-unknown-fallback`, and
`scenario-prefix-boundary` fail if the owner gate is omitted, inverted, or
matched across a path-segment boundary.

---

## PP-23: Repository-local change parser drifts from planner semantics

**Pattern:** A repository reconstructs merge bases, rename handling, deleted
paths, and revision identity before calling an external planner. The adapter can
silently disagree with the planner or bind a plan to a different tested
revision even when both components are individually deterministic.

**Domain:** CI adapters that translate Git history into path arguments for a
separate selection or validation tool.

**Structural solution:** Pass the exact base, head, and tested revisions to the
planner and retain its revision binding as the sole change-set evidence. Keep a
narrow repository-owned oracle only for the owner-domain decision that gates
execution, not as a second general-purpose change parser.

**Status:** SOLVED

**Proved by:** `scripts/ci/ferris-validation-domains.mjs` no longer parses
name-status output or constructs changed/deleted path arguments. The actual plan
uses Ferris revision options, while `git diff --quiet -- web/docs` remains an
independent owner-selection oracle.

**Test:** The Ferris web-docs shadow workflow must retain a native
`revision_binding`, agree with the independent `web/docs` oracle, and complete
the repository-owned owner build.

Hosted run `33349539121` exercised 2,143 derived paths and retained a 2.04 MB
plan, proving the adapter's explicit output bound. Its plan, change-set, and
dirty-state binding identities matched an exact Windows replay.
