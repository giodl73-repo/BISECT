# BISECT foreign runtime roles

The browser and Python bindings declare the binary role because they expose
the runtime entry points. The browser Request and MultiscaleRequest types
represent adapter-specific serialized input and stay at that boundary.

Cargo manifest metadata and a BICK advisory replay verified both roles.
Full Cargo metadata hit a local registry unpack error. Other workspace
dependency findings remain open.
