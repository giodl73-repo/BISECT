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
