# RCOUNT canonical package hashing

On BISECT base aa45e35c, canonical JSON, record and package hashes move
with the ledger types into rcount-contract. The contract also exposes the
existing error type so the core and I/O interfaces preserve their error
variants and conversion behavior. rcount-core retains its public re-exports.
Package readers and writers use the contract directly. The I/O crate still
calls the core verifier from verify_summary_basic_dir, which remains a
separate dependency finding.

Locked offline tests passed across RCOUNT core, audit, I/O and the RHIST
adapter, with 166 tests passed in total.
