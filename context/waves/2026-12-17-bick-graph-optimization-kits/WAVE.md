# BISECT graph and optimization kits

rgraph-core and ropt-core expose domain-neutral graph and optimization
algorithms. Both have zero internal normal dependencies in BICK metadata.
DirectedWeightedGraph, NodeIndex, and ObjectiveVector describe inputs to
the kit algorithms and stay with the algorithms that consume them.

The advisory scan confirmed both kit roles. Locked offline tests for the
two crates passed with 98 tests passed and 10 ignored.
