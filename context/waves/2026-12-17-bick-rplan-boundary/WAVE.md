# BISECT RPLAN boundary

On BISECT base 84368222, rplan-core owns the district plan and context
contracts, including their canonical validation and hash rules. The
serialization and audit crates declare implementation roles. Audit reads
through rplan-io only when loading test fixtures, so it uses a development
dependency.

Locked offline tests for all three crates passed (43 tests). BICK confirms
that the core has no internal normal dependencies and that the audit and
I/O crates each have one normal dependency, on the core contract. None of
these three crates has a disallowed outgoing edge.
