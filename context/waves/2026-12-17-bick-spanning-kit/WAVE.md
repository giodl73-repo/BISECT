# BISECT spanning-tree kit

On BISECT base 7fd4e51c, the original seeded Wilson and Kruskal tree
samplers move to bisect-spanning without source changes. The ensemble
module retains its existing public imports. Pareto crossover uses the
kit directly. BICK confirms the Pareto-to-ensemble edge is gone.

The ensemble tests exposed checkout-dependent evidence hashes. Scoped
Git attributes preserve the line endings the manifests already record.
No evidence blobs changed. Locked offline kit, ensemble, and Pareto
tests passed with 206 tests and five ignored.
