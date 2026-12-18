# Shared deterministic BISECT split schedule

On BISECT base 7fd4e51c, the split schedule and depth helpers move to
bisect-schedule with their tests. bisect-core preserves the prior import
paths. ILP uses the schedule and graph kits, and declares its
implementation role. BICK finds no disallowed outgoing ILP dependencies.
Locked offline schedule, engine, and ILP tests passed (236 tests).
