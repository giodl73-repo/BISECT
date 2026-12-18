# BICK entry point and implementation roles

Declare bisect-ops a binary. Cargo exposes its command entry point, and its dependencies provide data loading, rendering and plan I/O. Declare bisect-analysis, bisect-apportion, bisect-map and bisect-report implementations. Each exposes project behavior through a library, with no binary target.

On base 13a9a3e5, BICK reports nine missing role declarations after this change, down from fourteen. The thirteen existing disallowed dependency findings remain advisory. No dependency or target configuration changed.

The five-package Cargo test run passed 947 tests with one ignored. The bisect-ops help command succeeded.
