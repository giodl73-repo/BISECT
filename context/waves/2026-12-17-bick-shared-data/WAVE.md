# BISECT shared data ownership

The manifest reader, location registry, and policy helpers belong to
bisect-data. The CLI re-exports its existing public paths. The terminal
and web applications use bisect-data directly. The terminal application
declares its binary role and invokes the CLI executable for runs.

BICK reports two normal workspace dependencies for bisect-tui and no
disallowed dependency for it. Its colocated library still supplies the
binary's UI modules. The web package also declares the binary role. Its
command compatibility tests use the real CLI parser through a development
dependency. Cargo's normal dependency tree for bisect-web excludes bisect-cli.
BICK reports two normal workspace dependencies for bisect-web and the
existing mixed native target advisory.

Validation passed for the 131 bisect-data library tests and the locked
all-target Cargo check of the CLI, terminal and web packages.
