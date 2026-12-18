# BICK remaining implementation roles

At BISECT 87dcf3cf, eight library packages lacked a role declaration.
The core, data, runner, ensemble, SMC, and multiscale crates own algorithm
or IO behavior. The bundled RCOUNT audit and district crates own verification
and aggregation behavior. Their declared roles match the active GRAPH RCOUNT
manifests.

The role declarations leave 102 normal dependencies and a four-package
longest chain. BICK enforcement now reports no missing roles and seven
blocking implementation edges. The runner depends on Ensemble, ILP, and SMC.
RCOUNT audit and district each depend on RCOUNT core and IO. A declaration
reports these boundaries explicitly. The repair belongs with runtime
composition and the RCOUNT package boundary.

The locked offline Cargo check passed for bisect-cli, bisect-ops,
bisect-multiscale, and rcount-cli. Git diff checking passed with CRLF
recognized as a line ending. Hosted checks are pending.
