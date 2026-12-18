# BICK spanning-tree dependency

SMC and Pareto use the ensemble crate only for graph-level spanning-tree primitives. Move the existing module byte for byte to rgraph-core and preserve the ensemble import path through a re-export.

Against BISECT main at 5fdf0517, BICK reports 104 normal workspace edges (down from 106), 12 disallowed edges (down from 14), and a longest normal chain of five packages (down from six).

The rgraph-core, bisect-smc, and bisect-pareto Cargo test run passed 211 tests with 11 ignored. The ensemble library run passed 105 tests and hit two Windows evidence-fixture hash mismatches addressed by BISECT #95. A run excluding those two fixtures passed all 105 remaining ensemble tests.
