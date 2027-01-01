# BISECT — Algorithmic Redistricting

How could a legislature or redistricting commission draw a candidate map
that staff and the public can retrace? BISECT turns Census geography and
population into reviewable congressional and state-legislative districting
experiments. It brings generation, analysis, maps, and evidence into one
research workflow.

<a href="#bisection-rounds--minnesota-8-districts-3-rounds"><img src="docs/figures/minnesota_round_3.png" alt="BISECT Minnesota research map with eight numbered regions after the third splitting round" width="430"></a>

*The Minnesota example shows one result of recursive bisection. Select it
to see how the regions emerge over all three rounds.*

A reviewer can ask which inputs and rules produced the boundaries, how
the populations compare, and where the algorithm made a split. Use the
[research showcase](SHOWCASE.md) for a tour, or follow the
[Vermont 2020 walkthrough](examples/vermont-2020-walkthrough/) to run the
pipeline on a one-district example. The map and analysis give a deliberating
body evidence to work with. The body still owns its criteria, public process,
and final decision.

**Series:** [Election Systems](https://github.com/giodl73-repo/giodl73-repo/blob/main/series/election-systems.md).

**Review roles:** This repo uses
[ROLES](https://github.com/giodl73-repo/CHARTER/tree/main/projects/roles), the `.roles` convention for
repository-local review panels.

## Show someone (start here)

Search the [BISECT research site](https://giodl73-repo.github.io/BISECT/) for maps,
findings, verification evidence, and walkthroughs. The
[laboratory](https://giodl73-repo.github.io/BISECT/laboratory/) includes the saved
2020 pilot results and a downloadable comparison table.

New computer or removable data drive: [portable data setup](docs/PORTABLE_DATA.md).
Editable maps and offline atlas packages: [QGIS publication pilot](docs/PUBLICATION_QUICKSTART.md).

Hand the repo to an election researcher or an algorithm implementer without a
maintainer tour:

| Audience | Path | Time |
|---|---|---|
| **Election researcher / journalist** | [Research search](https://giodl73-repo.github.io/BISECT/) or [researcher brief](docs/show/researcher-brief.md) | 15–25 min |
| **Algorithm implementer** | [SHOWCASE.md](SHOWCASE.md) → [implementer brief](docs/show/implementer-brief.md) → [algorithm explorer](docs/quickstart/quickstart-algorithm-explorer.md) | 20–40 min |
| **Either, hands-on** | [Vermont 2020 walkthrough](examples/vermont-2020-walkthrough/README.md) | 2–5 min after build |
| **Experiment laboratory** | [Local web UI](docs/guides/web-laboratory.md): state and national runs, dimension controls, maps and comparisons | Start with `scripts/web/start_lab.ps1` |
| **Public saved experiments** | [Static catalog guide](docs/guides/precomputed-laboratory.md): build reviewed experiment matrices and publish a GitHub Pages viewer | No compute server for visitors |

Research demonstration only — not court-ready, not an official score, not a
fairness certificate. Claim boundaries:
[docs/vtrace/COMMUNICATIONS_STRATEGY.md](docs/vtrace/COMMUNICATIONS_STRATEGY.md).

Active research: [districting-rule development roadmap](docs/specs/2026-09-09-districting-rule-development-roadmap.md).
Pause/resume: [2026-09-10 checkpoint](docs/specs/2026-09-10-research-resume-checkpoint.md).
Merged-source replay caveats: [main integration record](docs/specs/2026-09-10-main-integration.md).
Latest [RI adjacent-swap diagnostic](docs/experiments/ri-adjacent-swaps-2020/README.md):
adjacent two-block exchanges do not escape the six single-block stopping states.
Assignments remain connected, within the fixed population band, and split
three counties. Broader moves and full-plan bakeoffs remain open.

## R package family

BISECT is the primary application consumer of a reusable civic-evidence family:

```text
                    ┌→ RPLAN  — district-plan packages, IO, and audits ─┐
RLINE — kernels ────┤                                                   ├→ BISECT
                    └→ RCOUNT — count packages and audit replay ────────┘
```

| Repo | Responsibility |
|------|----------------|
| [RLINE](https://github.com/giodl73-repo/GRAPH/tree/main/projects/rline) | Product-neutral graph, context, statistics, optimization, and history kernels. |
| [RPLAN](https://github.com/giodl73-repo/GRAPH/tree/main/projects/rplan) | Portable district-plan representation, interchange, hashing, and audit certificates. |
| [RCOUNT](https://github.com/giodl73-repo/GRAPH/tree/main/projects/rcount) | Election-count package verification, reconciliation, aggregation, and audit replay. |
| **BISECT** | Redistricting generation, analysis, maps, reports, verification, and research workflows. |

Reusable contracts move outward into RLINE, RPLAN, or RCOUNT; BISECT retains
application policy, algorithms, maps, reports, and research.

BISECT currently carries an embedded RCOUNT crate snapshot. RCOUNT's
[family contract](https://github.com/giodl73-repo/GRAPH/blob/main/projects/rcount/docs/family-contract.md)
is the upstream compatibility and migration authority for that snapshot;
BISECT's application and legal-policy boundaries remain local.

## Maintenance ownership

The active steward is Gio (`giodl73-repo`). Runtime `.bisect.lock` files are
created on demand; `.redist.lock` is obsolete pre-rename coordination state.
Neither is evidence or source material, and both must remain untracked.
Removing the three historical zero-byte sentinels reduces the canonical tracked
footprint from 13,081 to 13,078 files without weakening fixtures, manifests, or
retained failure witnesses.

`bisect` draws congressional and state-legislative districts that are compact, population-balanced, and reviewable from first principles for supported chambers, states, and census years. Evidence-producing label-pipeline runs record hashes and provenance for byte-level verification; historical outputs may need regeneration or supplemental manifests before release-level replay claims.

## How it works

**In plain terms:** treat a state as a graph of Census units. Two units are
connected when they share a boundary; longer boundaries receive greater
weight. A region assigned `k` districts is split into
`floor(k/2)` and `ceil(k/2)`-district children, with population targets in that
same ratio. Repeat until every leaf contains one district.

Formally: tracts are nodes; edge weight = shared boundary length. Minimising the total weight of edges cut minimises cut-boundary length, which is the mechanism behind the observed **Polsby–Popper compactness gains** without directly optimising Polsby–Popper.

In the default geographic mode, **no political or racial data enters the algorithm**. VRA mode uses demographics only for edge weighting; it is mutually exclusive with partisan-weighted mode per the project’s post-*Callais* legal model.

### The certified version

The practical nationwide implementation currently uses METIS to find each cut
quickly. METIS is a heuristic: it can produce a strong cut, but it does not
prove that no better cut exists.

**Certified Recursive Bisection** preserves the same BISECT tree and replaces
that unproved choice with a mathematical claim at every node:

1. no connected cut has better population balance;
2. at that balance, no cut has lower weighted boundary;
3. at both bounds, no lexicographically earlier cut exists; and
4. the child certificates chain into one unique final plan.

For California, the enacted tree remains:

```text
52 -> 26/26 -> 13/13 -> 6/7 -> ... -> one-seat leaves
```

The solver is not allowed to change that structure. It only proves the best cut
within each required step.

| Capability | Status |
|---|---|
| Exact per-cut objective and canonical tie-break | Implemented |
| Bounded optimality/infeasibility certificates | Implemented |
| Recursive certificate tree and RPLAN binding | Implemented |
| Staged public cut ceremony, CLI, and prefix verifier | Implemented |
| Hostile certificate/tree verification corpus | Implemented |
| Rhode Island 25,649-block connected RCTX | Implemented |
| Compact parent/depth OPB proof requests | Implemented; bounded proof verified |
| RoundingSat proof generation and VeriPB checking | Pinned WSL smoke proof verified |
| First full State exact certificate | Not yet achieved |
| Six one-district State certificates | Verified wall-to-wall at block level |
| HI/NH two-district operational roots | Verified; population optimum proved |
| NM/NV recursive operational trees | Verified; population optimum proved at every node |
| Small-State operational coverage sample | 10 States, 17 districts, 494,399 blocks |
| Rhode Island population-optimality stage | Proved by RoundingSat and VeriPB |
| Rhode Island boundary/canonical stages | Unresolved after documented timeouts |
| Rhode Island current connected incumbent | Weighted cut 43,047,238 |
| NRS v0.3 national operational baselines | 2000/2010/2020; 150 State-cycle packages; 27,398,654 blocks; 1,305 districts |
| NRS v0.3 clean-worktree replay | PASS; 150/150 governed assignment hashes matched from the M: data-vault corpus |
| NRS v0.3 national Tier 1--2 bakeoff regeneration | PASS; 50/50 assignment/subdivision and 50/50 common-block geometry slices |
| NRS v0.3 population-tolerance coverage | 1,155/1,155 recursive nodes independently verified |
| NRS v0.3 arithmetic-floor equality | 13/1,155 nodes proved |
| NRS v0.3 weighted-boundary / canonical proof | 0/1,155 nodes; exact-objective frontier remains open |
| Rhode Island zero-population cut cleanup | 36,496 weighted-cut reduction at unchanged population |
| Rhode Island equal-population swaps | Additional 429,150 cut reduction |
| Rhode Island 1-to-2 balanced exchanges | Additional 3,844,797 cut reduction |

This is the closest current path to a Huntington--Hill-style rule: Congress
chooses the inputs, recursive structure, objective order, and island rule once;
software then executes those choices without line-drawer discretion and proofs
settle whether execution was correct.

**[Read the plain-language certified BISECT explainer →](docs/concepts/certified-recursive-bisection.md)**

**[Read the staged public cut-ceremony specification →](docs/specs/2026-09-09-certified-sequential-bisection-ceremony.md)**

**[Read the certified-ceremony bakeoff protocol →](docs/specs/2026-09-09-certified-ceremony-bakeoff-extension.md)**

**[Read the U.21 methods paper →](docs/papers/U.21+certified-recursive-bisection.pdf)**

Reproduce the bounded ceremony bakeoff from a Windows checkout:

```powershell
cargo build -p bisect-cli
py scripts/research/verify_certified_ceremony_bakeoff.py `
  docs/examples/certified-ceremony-bakeoff `
  --bisect target/debug/bisect.exe
```

This fixture verifies a complete two-round transcript and rejects a timestamp
mutation. It is a bounded software/procedure test, not a State-scale result or
an externally witnessed public ceremony.

**[Track the autonomous nationwide 2020/2010/2000 roadmap →](context/waves/CERTIFIED_NATIONAL_ROADMAP.md)**

### Bisection rounds — Minnesota (8 districts, 3 rounds)

| Round 1 (1 → 2) | Round 2 (2 → 4) | Round 3 (4 → 8) |
| :---: | :---: | :---: |
| ![](docs/figures/minnesota_round_1.png) | ![](docs/figures/minnesota_round_2.png) | ![](docs/figures/minnesota_round_3.png) |

### Bisection rounds — Alabama (7 districts, 3 rounds)

| Round 1 (1 → 2) | Round 2 (2 → 4) | Round 3 (4 → 7) |
| :---: | :---: | :---: |
| ![](docs/figures/alabama_round_1.png) | ![](docs/figures/alabama_round_2.png) | ![](docs/figures/alabama_round_3.png) |

## What the baseline can establish

Bisection provides a **partisan-input-excluded geographic benchmark**. It
reduces line-drawing discretion by applying a published equal-population
geographic procedure, but its compactness, structure, resolution, and parameter
choices still encode values and require public justification.

It's also **transparent**. You can watch each round in the dashboard and see exactly how a 52-district California map emerges from 6 rounds of bisection. No black box — just a sequence of cuts.

For the heuristic pipeline, the defensible claim remains procedural and
bounded: “this map is the output of running this published algorithm on these
published inputs.” For a completed certified pipeline, the stronger claim would
be: “this is the unique map selected by the enacted recursive objective, and
independent proof checking confirms that no better permitted cut exists.”
Neither claim establishes substantive fairness, VRA compliance, community
preservation, or the absence of partisan effects.

---

## Who it's for

| Who you are | Start here | Time |
|---|---|---|
| Court-appointed special master | [docs/quickstart/quickstart-special-master.md](docs/quickstart/quickstart-special-master.md) | 5–10 min |
| Academic researcher | [docs/quickstart/quickstart-researcher.md](docs/quickstart/quickstart-researcher.md) | 10–15 min |
| §2 plaintiff's expert (post-Callais) | [docs/quickstart/quickstart-callais-expert.md](docs/quickstart/quickstart-callais-expert.md) | 30–60 min |
| State legislative staff | [docs/quickstart/quickstart-state-staff.md](docs/quickstart/quickstart-state-staff.md) | 5 min/iteration |
| Civic advocacy group | [docs/quickstart/quickstart-civic-advocate.md](docs/quickstart/quickstart-civic-advocate.md) | 15–30 min |

**[→ 207 indexed research papers across 23 tracks](docs/PAPERS.md)**

First time? Run **`bash bootstrap.sh`** (Linux/macOS) or **`bootstrap.bat`** (Windows) — ≤ 10 minutes from `git clone` to first run.

---

## Public Research Press

The workbench is large, so public-facing research is staged through
`research/journals/`.

| Journal | Purpose |
|---------|---------|
| [District Studies](research/journals/district-studies/) | What the research shows before adoption arguments. |
| [The Districting Review](research/journals/the-districting-review/) | How practitioners would use or adopt an algorithmic baseline. |
| [The Evidence Standard](research/journals/the-evidence-standard/) | How claims are verified, calibrated, and challenged. |

District Studies Vol. 1 is currently in **audition**; the other nine planned
issues remain **seed** issues. They are not yet locked public issues. Start with
[the journal overview](research/journals/README.md) and
[the factory queue](research/journals/FACTORY-QUEUE.md).

---

## Quick start

```bash
# Build the binary
cargo build --release

# Download 2020 census data
bisect fetch --year 2020

# Draw all 50 congressional maps (runtime depends on hardware and data cache)
bisect build official_2020 --year 2020 --workers 8

# Analyze: compactness, VRA, partisan lean, splits
bisect label-analyze official_2020 --year 2020 --types all

# Generate a report
bisect label-report official_2020 --year 2020 --format html json
```

---

## What it does

**Draw districts** — any chamber, any district count, any census year:

```bash
bisect state --state WA --districts 98 --chamber house    # 98-seat state house
bisect state --state WA --chamber congressional           # congressional (from config)
bisect states --year 2020 --workers 8                     # all 50 states in parallel
```

**Analyse plans** — compactness, VRA opportunity diagnostics, partisan lean, county splits, contiguity:

```bash
bisect label-analyze my_plan --year 2020 --types all
```

**Compare plans** — side-by-side metrics, Jaccard similarity, partisan differences:

```bash
bisect label-compare plan_v1 plan_v2 --year 2020
```

**Verify integrity** — SHA-256 audit chain from config → build → analysis → report:

```bash
bisect label-verify official_2020 --year 2020
```

**Generate reports** — HTML, JSON, or PDF with full provenance:

```bash
bisect label-report official_2020 --year 2020 --format html json pdf
```

---

## Results at a glance

**Governed block-level NRS v0.3 evidence:**

| Evidence | Result |
|---|---|
| National coverage | 2000, 2010, and 2020; 50 States and 435 districts per cycle |
| Population and connectivity | 1,155/1,155 recursive nodes passed the frozen operational checks |
| Structural stability | 120 node signatures common to all cycles; 18 States retain exact all-cycle tree topology |
| County splits | 1,812 / 1,819 / 1,823 for 2000 / 2010 / 2020 |
| Tract splits | 17,268 / 18,800 / 20,288 for 2000 / 2010 / 2020 |
| Exact proof coverage | Arithmetic floor 13/1,155; weighted boundary 0/1,155; canonical 0/1,155 |
| Clean-worktree source replay | 150/150 governed State-cycle assignment hashes matched; national Tier 1--2 regeneration passed |
| Block-level ensemble replay | Rhode Island Stage 1 and all six NH/NM/GA v3 State-kernel runs regenerated exactly |
| Block-level ensemble convergence | Rhode Island passed; NH and NM passed v3; GA failed the frozen all-or-nothing gate, so v3 closed non-converged |

These results cover operational assignment conformance and descriptive
structure/subdivision metrics. They do **not** establish partisan fairness,
VRA compliance, legal validity, cross-cycle improvement, or exact
weighted-boundary/canonical optimality. Start with the
[three-cycle comparison](docs/experiments/nrs-cross-decade-2000-2020/comparison/README.md),
[geographic audit](docs/experiments/nrs-v0.3-national-geographic-splits/README.md),
and [fresh-clone verifier bundle](docs/external/nrs-v0.3-national-verification/README.md).
The governed block-level ensemble evidence is separately bounded: see the
[Rhode Island gate](docs/experiments/nrs-v0.3-block-ensemble-gate/README.md) and
[NH/NM/GA v3 closeout](docs/experiments/nrs-v0.3-block-ensemble-expansion-v3/README.md).
Exact replay establishes deterministic execution, not mixing or sampler
equivalence, and the failed Georgia diagnostics prevent a multi-State or
national convergence claim.

**Legacy tract-level 2020 research snapshot (not the NRS v0.3 block baseline):**

| Metric | Algorithmic | Enacted | Change |
|--------|-------------|---------|--------|
| Mean Polsby–Popper | **0.361** | 0.296 | **+22%** |
| States beating enacted maps | 37 / 44 | — | |
| Partisan outcome (ApportionRegions) | 223D / 209R | — | Tracks 51.6% D vote share |

North Carolina ($k=14=7\times 2$): ApportionRegions gives **7D/7R** vs. standard bisection 5D/9R — structure, not criterion, drives partisan outcomes.

**[View all dashboards →](https://giodl73-repo.github.io/BISECT/)** — 2020, 2010, VRA results, round-by-round bisection maps.

**Evidence status:** the tract-level compactness and election-overlay metrics
above are historical empirical research claims, not outputs of the governed
NRS v0.3 assignments and not legal conclusions. Cite their specific
paper/dashboard provenance rather than combining them with the block-level
national package.

**VTRACE status:** the control baseline starts at
[`docs/vtrace/INDEX.md`](docs/vtrace/INDEX.md). Current posture is
`internal_engineering_baseline_only`: maintainers may continue controlled
internal work, but public release, legal/court, external-user, and clean
reproducibility readiness remain blocked until the named VTRACE DCR gates pass.
Use
[`docs/vtrace/COMMUNICATIONS_STRATEGY.md`](docs/vtrace/COMMUNICATIONS_STRATEGY.md)
before changing public/operator wording or claim posture.

---

## Track record

The governed NRS v0.3 procedure now has complete, independently verified
operational baselines for 2000, 2010, and 2020. The structural comparison finds
120 common node signatures and 18 States with exact tree topology across all
three cycles. Cross-cycle district-assignment overlap remains uncomputed
because the block universes require a valid relationship crosswalk or geometry
overlay.

---

## The case for a federal statute

*Rucho v. Common Cause* (2019) closed the federal-court door on partisan gerrymandering. Roberts' opinion explicitly invited Congress to act.

The current thesis ([B.02](docs/papers/B.02+one-federal-law.pdf)) is a
**benchmark-and-disclosure standard**: every State publishes a precommitted
geographic benchmark, the final legal plan, every changed unit, alternatives,
effects, public comments, and reasons. The benchmark is evidence, not the
mandatory final map. ApportionRegions remains a research comparator rather than
the canonical statutory profile.

Drafts: [`docs/legal/`](docs/legal/) — bill text, policy memo, one-pager, and state-court companion ([`FAIRNESS_DOCTRINE.md`](docs/legal/FAIRNESS_DOCTRINE.md)).

**North Star:** an
[Exact Canonical Benchmark](docs/specs/2026-07-10-exact-canonical-benchmark-north-star.md)
with enacted axioms, lexicographic optimization, canonical tie-breaking, and
an independently verified proof certificate. Bounded split/tree certificates,
hostile verifier corpora, proof-request compilation, and Rhode Island's
connected block RCTX are implemented. The versioned NRS program progressed
from the complete 2020 v0.1 reference run to NRS v0.3 operational baselines for
2000, 2010, and 2020. The remaining frontier is scalable external proof
generation/checking; METIS-derived split incumbents remain heuristic for every
unproved exact objective.

---

## Research papers

207 indexed papers across 23 active tracks. Every indexed row currently links
a committed PDF; evidence posture still varies from protocol or synthetic
fixture to package-backed empirical work.
**[→ Full index at docs/PAPERS.md](docs/PAPERS.md)**

### Track A — Synthesis
| | |
|--|--|
| [A.0](docs/papers/A.0+synthesis-metapaper.pdf) | National-scale demonstration: 50 states, three census decades |
| [A.1](docs/papers/A.1+portfolio-guide.pdf) | Portfolio guide: how the tracks relate, reading order |
| [A.2](docs/papers/A.2+portfolio-summary.pdf) | Portfolio summary: all major findings in one document |

### Track B — Algorithm Foundations
| | |
|--|--|
| [B.0](docs/papers/B.0+algorithm-design-overview.pdf) | Bakeoff: compactness–proportionality paradox across 8 algorithm modes |
| [B.02](docs/papers/B.02+one-federal-law.pdf) | Federal benchmark-and-disclosure proposal |
| [B.1](docs/papers/B.1+recursive-bisection.pdf) | Recursive bisection baseline (50 states, 2020) |
| [B.2](docs/papers/B.2+edge-weighted-bisection.pdf) | Edge-weighted bisection: +22% compactness, mean PP 0.361 |
| [B.3](docs/papers/B.3+multi-vs-edge.pdf) | Single-objective vs. multi-constraint METIS |
| [B.4](docs/papers/B.4+adaptive-bisection.pdf) | Equivalence of recursive and n-way bisection under edge weighting |
| [B.5](docs/papers/B.5+nway-vs-recursive-general.pdf) | N-way vs. recursive: general comparison across all chambers |
| [B.6](docs/papers/B.6+computational-complexity.pdf) | Computational complexity: O(n log² n), empirically O(n¹·⁰⁷) |
| [B.7](docs/papers/B.7+solution-space-and-seed-sensitivity.pdf) | Seed sensitivity: CV < 2% for 96% of states |

### Track T — Plan Construction
| | |
|--|--|
| [T.1](docs/papers/T.1+geosection-ratio-optimal-bisection.pdf) | GeoSection: ratio-optimal first bisection, isoperimetric normalisation |
| [T.2](docs/papers/T.2+areasection-dual-population-area-constraint.pdf) | AreaSection: dual [population, area] constraint, 76% seat stability |
| [T.3](docs/papers/T.3+subdivision-respecting-redistricting.pdf) | County-sticky weights: 34% fewer county splits at 3% compactness cost |
| [T.4](docs/papers/T.4+apportion-regions.pdf) | ApportionRegions: prime-factor tree, NC 7D/7R, national 223D/209R |
| [T.5](docs/papers/T.5+proportional-section.pdf) | ProportionalSection: proportionality paradox and Rodden-gap finding |
| [T.6](docs/papers/T.6+nestsection-nested-multi-chamber.pdf) | NestSection: senate = 2 × house spine compatibility |
| [T.7](docs/papers/T.7+vrasection-minority-opportunity-bisection.pdf) | VRASection: minority alignment, post-Callais disentanglement |
| [T.8](docs/papers/T.8+stabilitysection-cross-census-stability.pdf) | StabilitySection: tree stability 2000–2020 |
| [T.9](docs/papers/T.9+multi-reapportionment-stability.pdf) | Multi-reapportionment stability under seat gains and losses |
| [T.10](docs/papers/T.10+centroidal-voronoi.pdf) | Centroidal Voronoi district construction |
| [T.11](docs/papers/T.11+cvd-geographic.pdf) | Geographic CVD with projected centroids |
| [T.12](docs/papers/T.12+bfs-growth.pdf) | BFS region-growing construction baseline |
| [T.13](docs/papers/T.13+moving-knife.pdf) | Moving-Knife redistricting for Reock-oriented construction |

Planned construction slots: spectral partitioning, capacity-constrained
clustering, hierarchical regionalization, and flow-based construction.

### Track U — Search and Optimization
| | |
|--|--|
| [U.1](docs/papers/U.1+convergence-sweep.pdf) | ConvergenceSweep: T=600 sufficient, statutory seed formula |
| [U.2](docs/papers/U.2+parameter-sensitivity.pdf) | Parameter sensitivity: partisanship insensitive to tuning |
| [U.3](docs/papers/U.3+simulated-annealing.pdf) | Simulated Annealing: heuristic edge-cut optimization |
| [U.4](docs/papers/U.4+parallel-tempering.pdf) | Parallel Tempering: multi-chain optimization/search |
| [U.5](docs/papers/U.5+adaptive-multiscale.pdf) | Adaptive Multiscale MCMC |
| [U.6](docs/papers/U.6+ilp-redistricting.pdf) | Exact ILP redistricting and optimality certificates |
| [U.7](docs/papers/U.7+pareto-redistricting.pdf) | Pareto / NSGA-II multi-objective search |
| [U.8](docs/papers/U.8+percentile-sweep.pdf) | PercentileSweep — statutory choice of legal posture |
| [U.9](docs/papers/U.9+bisection-ensemble.pdf) | BisectionEnsemble — local ReCom at each bisection node |
| [U.10](docs/papers/U.10+bisect-ensemble.pdf) | bisect-ensemble — Rust ReCom at 2500× speed |
| [U.11](docs/papers/U.11+resolution-aware.pdf) | Resolution-aware redistricting |
| [U.21](docs/papers/U.21+certified-recursive-bisection.pdf) | Certified recursive bisection and proof-carrying cuts |

The U-track now includes the full search/certification spine through U.21.

### Track C — Validation
| | |
|--|--|
| [C.1](docs/papers/C.1+maup-sensitivity.pdf) | MAUP sensitivity: robust across 130× unit-count range |
| [C.2](docs/papers/C.2+cross-census-validation.pdf) | Cross-census validation: compactness varies only ~10% across decades |
| [C.3](docs/papers/C.3+temporal-stability.pdf) | Five-State 2010–2020 tract-overlap pilot; separate from the NRS v0.3 national structural comparison |
| [C.4](docs/papers/C.4+longitudinal-analysis.pdf) | 20-year longitudinal analysis: enacted maps improving, gap narrowing |
| [C.5](docs/papers/C.5+efficiency-gap-analysis.pdf) | Efficiency gap: near-zero gaps as byproduct of geometric neutrality |

### Track D — Voting Rights Act
| | |
|--|--|
| [D.0](docs/papers/D.0+vra-compliance.pdf) | VRA opportunity diagnostics via vra-aligned edge weighting |
| [D.1](docs/papers/D.1+threshold-analysis.pdf) | Exploratory demographic threshold for geographic opportunity |
| [D.2](docs/papers/D.2+nway-vs-recursive-vra.pdf) | N-way vs. recursive for VRA-compliant redistricting |
| [D.3](docs/papers/D.3+compactness-tradeoff.pdf) | VRA–compactness tradeoff: real but bounded |

### Track E — Experimental Extensions
| | |
|--|--|
| [E.1](docs/papers/E.1+multi-member-districts.pdf) | Multi-member districts: reduces compactness–VRA tension |
| [E.2](docs/papers/E.2+county-representation.pdf) | Direct county representation: eliminates district-drawing |
| [E.3](docs/papers/E.3+national-redistricting.pdf) | National redistricting without state boundaries |
| [E.4](docs/papers/E.4+partisan-similarity-districts.pdf) | Partisan similarity districts: geographic sorting creates safe seats |
| [E.5](docs/papers/E.5+party-based-allocation.pdf) | Partisan fairness through algorithmic districting |
| [E.6](docs/papers/E.6+international-applications.pdf) | International applications: parliamentary single-member systems |

### Track N — Population Counting
| | |
|--|--|
| [N.0](research/tracks/N-population-counting/N.0+population-counting-overview/) | Population definition overview: total population, prison adjustment, college students, noncitizens, military |
| [N.1](research/tracks/N-population-counting/N.1+prison-gerrymandering/) | Prison-gerrymandering: adjustment mechanics and legal posture |
| [N.2](research/tracks/N-population-counting/N.2+college-student-counting/) | College-student counting: home-address adjustment for campus tracts |
| [N.3](research/tracks/N-population-counting/N.3+noncitizen-vap/) | Citizen-VAP comparison: where total population and CVAP diverge |
| [N.4](research/tracks/N-population-counting/N.4+military-overseas/) | Military and overseas population treatment |
| [N.5](research/tracks/N-population-counting/N.5+total-vs-citizen-vap-comparison/) | Total vs. citizen VAP: 50-state comparison and statutory recommendation |

---

## Reference

### Named plans — the label workflow

Plans are referenced by **labels** (short names like `official_2020`) that resolve to all paths by convention. Every stage writes a SHA-256 that chains to the previous stage: **config → build → analysis → report**.

```bash
bisect build <label>              # draw districts
bisect label-analyze <label>      # run metrics
bisect label-report  <label>      # generate report
bisect label-verify  <label>      # verify SHA chain
bisect ls                         # list all plans
bisect show <label>               # plan details
bisect mv <old> <new>             # rename
bisect label-compare <a> <b>      # side-by-side diff
```

Config file (`configs/<label>.yml`):
```yaml
name: official_2020
algorithm:
  structure: prime-factor     # ApportionRegions
  weights: county             # county-sticky
  search: convergence         # walk seeds until T non-improving
  convergence_threshold: 600
  balance_tolerance: 0.5
workers: 8
years: ["2020", "2010", "2000"]
```

### Algorithm options

Every run is defined by four orthogonal choices:

| Layer | Flag | Options |
|-------|------|---------|
| **Engine** | `--metis-engine` | `c-ffi` (default), `bisect-metis` (portable, no C), `gpmetis` (planned) |
| **Structure** | `--structure` | `standard-bisect`, `prime-factor`, `ratio-optimal`, `ratio-optimal-area`, `ratio-optimal-vra`, `nway`, `compact-polsby` |
| **Weights** | `--weights-override` | `geographic` (default), `county`, `unweighted`, `vra-aligned`, `proportional` |
| **Search** | `--search` | `single` (deterministic), `multi` (N seeds), `convergence` (walk until T non-improving) |

**Engine note:** the default engine depends on how the binary was compiled.
`cargo build` → `c-ffi` (bundled C, fast, handles all k).
`cargo build --no-default-features` → `bisect-metis` (pure Rust, portable, no C toolchain needed).

See [`docs/BISECT_CLI.md`](docs/BISECT_CLI.md) for the complete flag reference.

---

## Getting the data

```bash
bisect fetch --year 2020 --workers 8    # download census data
bisect fetch --year all                  # all three census years
bisect fetch --year 2020 --release       # pre-built adjacency files (requires gh auth login)
```

---

## Project structure

```
crates/
  bisect-cli/       # All commands (build, state, fetch, analyze, map, …)
  bisect-apportion/ # ApportionRegions compositor, METIS engine dispatch
  bisect-core/      # Bisection, edge-weighting, FIPS, population balance
  bisect-data/      # TIGER reading, adjacency, .adj.bin serialization
  bisect-analysis/  # Compactness, VRA, political, demographic, bloc-voting
  bisect-map/       # SVG→PNG map rendering
  bisect-metis/     # Pure-Rust METIS (portable engine)
configs/            # YAML plan configs
docs/papers/        # 100+ compiled PDFs (committed)
research/tracks/    # LaTeX sources organised by series:
                    #   A-synthesis/  B-foundations/  C-validation/
                    #   D-vra-legal/  E-experimental/ F-legislative/
                    #   G-ensemble/   T-plan-construction/ U-search-optimization/
docs/legal/         # Model federal statute, fairness doctrine
docs/quickstart/    # Persona-specific quickstart guides
```

---

## Documentation

- **[`docs/BISECT_CLI.md`](docs/BISECT_CLI.md)** — complete CLI reference
- **[`docs/PAPERS.md`](docs/PAPERS.md)** — 207 indexed research papers across 23 tracks
- **[`docs/legal/`](docs/legal/)** — model statute, fairness doctrine
- **[`docs/quickstart/`](docs/quickstart/)** — persona guides
- **[`docs/CHANGELOG.md`](docs/CHANGELOG.md)** — version history

---

## Interactive dashboards

| Dashboard | Year | Link |
|-----------|------|------|
| 2020 results | 2020 | [Open →](https://giodl73-repo.github.io/BISECT/dashboard_2020.html) |
| 2010 results | 2010 | [Open →](https://giodl73-repo.github.io/BISECT/dashboard_2010.html) |
| 2000 results | 2000 | [Open →](https://giodl73-repo.github.io/BISECT/dashboard_2000.html) |
| VRA (2020) | 2020 | [Open →](https://giodl73-repo.github.io/BISECT/dashboard_vra.html) |

---

## License

BISECT uses [separate licenses](LICENSE):

- software, scripts, tests, schemas, and ordinary software documentation are
  MIT licensed;
- original research, design narratives, diagrams, and publication content are
  CC BY-NC 4.0, with commercial use requiring separate written permission from
  Gio Della-Libera; and
- source data, imported plans, maps, and derived artifacts retain
  source-specific rights and attribution requirements.

Versions previously distributed under MIT remain available under that license.
