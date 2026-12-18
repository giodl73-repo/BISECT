# BISECT spanning-tree kit

On BISECT base 7fd4e51c, the original seeded Wilson and Kruskal tree
samplers move to bisect-spanning without source changes. The ensemble
module retains its existing public imports. Pareto crossover uses the
kit directly. BICK confirms the Pareto-to-ensemble edge is gone.

The ensemble tests exposed checkout-dependent evidence hashes. Scoped
Git attributes preserve the line endings the manifests already record.
No evidence blobs changed. Locked offline kit, ensemble, and Pareto
tests passed with 206 tests and five ignored.

## SMC adoption

SMC now calls the same portable sampler directly from the kit merged in #91. This replaces one normal implementation dependency with a kit dependency. Against 13a9a3e5, the resulting audit reports 107 normal edges, 12 disallowed edges, and a longest chain of five packages.

The SMC test run passed 50 tests with three ignored. The default-feature runner check passed.
