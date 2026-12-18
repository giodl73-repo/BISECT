# BISECT CLI entry points

With the shared data migration at a500e1bc, bisect-cli has no production
workspace dependents. The web command compatibility tests still use the
real CLI parser as a development dependency. Declare binary roles for
bisect-cli and the RCOUNT, RHIST and RPLAN command-line entry points.

BICK reported no disallowed normal edges to or from these packages.
Locked offline Cargo checks passed for all four binary packages.
