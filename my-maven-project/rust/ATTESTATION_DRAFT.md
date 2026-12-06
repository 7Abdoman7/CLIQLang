# Draft attestation reasons (not applied; for the user to approve or edit)

Applying one: `rust-anything obligations attest --reason "<text>" <family>`

| Family | Draft reason |
|---|---|
| command | The `cliq` binary has no subcommands: it takes a file and flags. The interactive REPL commands (`f`/`forward`, `b`/`backward`, `state`, `r`/`reset`, `run`, `run <shots>`, `frun`, `rrun`, `draw`, `show`, `recompile`, `help`, `exit`/`quit`) are read from `CliqExecutor` and each has a recorded case (`r` and `quit` added as `cmd-r`, `cmd-quit`). |
| flag | The only flags are `--vqe` and `--skip-config` (read from `Main.main`); `--multi-pass` and `--advanced-compiler` were removed on purpose (ADR-023). All three outcomes have recorded cases. |
| route | HTTP routes exist only in the Spring web application (3 mappings in `CliqController`: `/api/execute`, `/api/health`, and the `/api` base), which is deferred (ADR-002) and waived; the CLI exposes none. |
| env | The CLI reads no environment variables and no user-set system properties; the one `System.getProperty` (`os.arch` in `BLASOptimizer`) is host detection whose obligations are waived. |
| export | The Java scan lists public static methods only. Instance methods, constructors, fields and nested types are not listed, but the product is a command-line program: its behaviour is reached through `Main.main` and the REPL, which 1531 recorded cases replay on both builds. Library-style exports are bound or waived one by one. |
| error-path | The Java scan reads `throw` lines in exported functions only. Errors raised elsewhere or by called code are not followed. Every error a user can reach from the CLI (usage, file not found, unrecognized syntax, angle and VQE errors, unknown gate) has a recorded case; library-internal errors were waived by group. |
