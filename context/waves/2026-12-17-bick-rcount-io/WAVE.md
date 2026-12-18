# RCOUNT I/O and verification boundary

On BISECT base b40a3883, the synthetic summary example and tests call the
package reader and verifier directly. They still check the verification
rules and the synthetic jurisdiction total on the decoded package. The
fixture-specific verify_summary_basic_dir helper has been retired. Its
callers should compose read_package_dir, verify_package and, for that
synthetic fixture, verify_jurisdiction_total.

rcount-io declares the implementation role with rcount-contract as its
only normal workspace dependency. rcount-core supplies examples and tests
through a development dependency. BICK reports no disallowed outgoing
edges for rcount-io. Locked offline tests for I/O, audit, and district
passed (105 tests), and the summary example passed a locked offline check.

## Audit package source contract

On BISECT base cc596ac1, the audit verifier consumes decoded packages
and source checks through AuditPackageSource. Native and browser callers
supply the existing directory or in-memory package readers. Rust callers
of the removed convenience functions can compose PackageDirectory or
PackageFileSource with verify_audit_package and use the transcript writer
separately. The rcount-io crate still exports its existing package types.

Locked offline validation passed 114 audit and CLI tests. The summary
fixture produced identical transcripts from the native and in-memory
adapters. The locked bisect-wasm check passed. BICK reports six blocking
edges on this branch, with audit to I/O removed.

## Ledger validation contract

On BISECT base 2395f5a6, RCOUNT audit and district aggregation consume the
same validation interface used in GRAPH. Native and browser entry points
supply StandardLedgerValidator, which delegates to the existing core
equations. Audit method identifiers now live in the contract and retain
their existing core exports. Rust callers of the audit and district
aggregation APIs now supply a validator.

The locked offline audit, district and CLI suites passed 124 tests.
The locked wasm32 compile check passed. BICK reports four remaining
blocked edges on this stack. The audit and district dependencies on
rcount-core remain available to examples and tests as development
dependencies.

After the district input change merged at 44f0ceb3, the CLI continues
to load package and plan input at the entry point and supplies the
standard ledger validator to district aggregation. The merged candidate
again passed 124 locked offline tests and the wasm32 compile check.
BICK reports zero RCOUNT blockers and three runner blockers.
