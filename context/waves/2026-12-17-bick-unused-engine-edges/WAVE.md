# Remove unused BISECT engine dependencies

On BISECT base 5926f0c9, neither bisect-data nor bisect-analysis imports
bisect-core. Remove the two direct dependencies and the corresponding
lockfile entries. BICK confirms both edges are gone. Locked offline
tests for the two packages passed with 486 tests.
