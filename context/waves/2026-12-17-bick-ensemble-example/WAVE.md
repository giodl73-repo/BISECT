# BISECT ensemble example dependency

At 64fed16d, real_trace was the only ensemble target importing bisect-data.
It now reads the adjacency graph through bisect-adjacency, declared as an
example-only development dependency. BICK drops one normal dependency
edge and the longest chain falls from six to five packages.

The locked real_trace example check passed on Windows. All 139 active
ensemble tests passed after materializing the manifest-matching line
endings of existing evidence fixtures in the local checkout. The two
hashed evidence packages require mixed fixture line endings. Their
tracked contents and manifests are outside this change.
