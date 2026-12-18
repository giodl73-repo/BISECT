
# BISECT RCOUNT model contract

On BISECT base 7a5cfd16, rcount-contract owns the serialized ledger and
audit evidence types. rcount-core re-exports those types and retains
verification, hashing, and fixtures. The RHIST adapter takes both models
as contracts and uses rcount-core only in tests for synthetic fixtures.

BICK verified the three changed roles and found no disallowed outgoing
edges from the core and the adapter. Locked offline verification passed
166 tests across core, adapter, I/O, and audit crates.
