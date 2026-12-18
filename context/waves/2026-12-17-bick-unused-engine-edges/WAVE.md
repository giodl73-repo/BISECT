# Remove unused BISECT engine dependencies

On BISECT base 5926f0c9, neither bisect-data nor bisect-analysis imports
bisect-core. Remove the two direct dependencies and the corresponding
lockfile entries. BICK confirms both edges are gone. Locked offline
tests for the two packages passed with 486 tests.


Six more unused dependencies were removed from the CLI, terminal UI,
multiscale engine and RHIST CLI. The report crate uses RPLAN core for
fixtures and keeps it as a development dependency. Production parsing
still uses RPLAN I/O.

Locked offline all-target checks passed for the five affected packages.
Focused tests passed with 390 tests and two ignored.
