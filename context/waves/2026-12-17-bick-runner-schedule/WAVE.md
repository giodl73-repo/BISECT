# BICK runner scheduling dependency

The runner now imports its split-schedule types directly from bisect-schedule. Production code no longer depends on bisect-core. The existing test that writes a METIS graph still uses bisect-core as a development dependency.

On base b9dc557e, the audit reports 11 disallowed dependencies, down from 12. The normal edge count remains 106 and the longest chain remains six packages. Git whitespace validation treats the existing CRLF source lines as line endings.

The no-default-features runner suite passed 295 tests with 13 ignored. The locked default-feature runner check passed. Hosted validation is pending.
