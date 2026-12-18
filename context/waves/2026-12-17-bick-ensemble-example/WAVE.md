# BISECT ensemble example dependency

At 64fed16d, real_trace was the only ensemble target importing bisect-data.
It now reads the adjacency graph through bisect-adjacency, declared as an
example-only development dependency. BICK drops one normal dependency
edge and the longest chain falls from six to five packages.

The locked real_trace example check passed on Windows. All 139 active
ensemble tests passed. Git attributes now reproduce the line endings
expected by the fixture manifests. A fresh index checkout with
core.autocrlf=false matched every referenced hash in all three packages.
