# Pareto audit composition

On BISECT base 34c9454f, the CLI owns selected-frontier package writing
and audit composition. The former bisect_pareto::audit entry points
move to bisect_cli::pareto_cmd::audit. The certificate round-trip test
moves with the writer. The CLI retains the command and output format.

BICK reports three internal dependencies for the Pareto implementation,
all kits. Its audit, plan and I/O dependencies are owned by the composing
CLI. Locked offline Pareto and focused CLI tests passed.
