# BICK runner rebalance dependency

The runner's standard and adaptive multiscale modes both use the same deterministic boundary-swap routine. The routine now lives in the existing graph kit alongside the connectivity check it uses. Its public path in bisect-multiscale remains available through a re-export. The move preserves the algorithm and its tests.

Against main at 5fdf0517, charter-repo bick reports 105 normal workspace edges (down from 106) and 13 disallowed dependencies (down from 14). The longest normal chain remains six packages.

The focused no-default-features test run for rgraph-core, bisect-multiscale, and bisect-runner passed 399 tests with 22 ignored. The default-feature bisect-runner check also passed.
