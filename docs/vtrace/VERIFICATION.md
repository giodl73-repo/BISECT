# Verification

The BISECT verification record covers the internal engineering baseline. Use
the [trace](TRACE.md) for each work package's verification obligation and the
[stage ledger](STAGE_EXECUTION.md) for the checks and outcomes already recorded.

| Check | Evidence | Scope |
|---|---|---|
| Import compatibility | [Compatibility matrix](IMPORT_COMPATIBILITY.md) | Named interop fixtures and the format-specific limits recorded in the matrix |
| Build, analyze, report, and verify | [Release smoke bundle](RELEASE_SMOKE_BUNDLE.md) | DCR-002 L1 for the recorded VT configuration |
| Reproducibility | [Reproducibility record](REPRODUCIBILITY_RUN.md) | Candidate evidence and clean-replay procedure. DCR-007 L2 remains open. |
| Operator workflow | [External walkthrough packet](EXTERNAL_WALKTHROUGH.md) | Internal simulation and packet. External-user L2 remains open. |
| Public evidence package | [Evidence package contract](EVIDENCE_PACKAGE_CONTRACT.md) | Internal checklist and contract. Concrete bundle review remains gated. |

The [release gate register](RELEASE_GATE_REGISTER.md) records the remaining
decisions and their required evidence.
