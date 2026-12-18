# BISECT geography kit

On BISECT base 5926f0c9, report imported the engine crate only for the
state FIPS lookup. The zero-dependency geography kit owns the original
lookup and tests. The core crate re-exports the existing API. Report
uses the kit directly and retains its existing RPLAN dependencies.

BICK confirms the report-to-engine edge is gone. Locked offline tests
passed with 487 tests and one ignored documentation example.
