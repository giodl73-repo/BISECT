# RPLAN algorithm lineage contract

On BISECT base 7fd4e51c, move the algorithm lineage record, its error
type and field validation to rplan-core. rplan-audit re-exports the old
public types and still checks lineage when producing or verifying
certificates. Clustering uses the audit crate only in integration tests.

Flow, column, local search and clustering declare implementation roles
and use the contract directly. BICK reports two allowed internal normal
dependencies for each crate. Locked offline tests passed (58 tests).
