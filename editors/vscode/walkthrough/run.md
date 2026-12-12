# Run it

Click the play button in the editor's top right corner (or press `Ctrl+Alt+R`, `Cmd+Alt+R` on a Mac).
A **CLIQ** terminal opens with the stepping prompt:

```
cliq> run
cliq> state
cliq> draw
```

`f` applies one gate, `b` undoes one, `run 1000` samples 1000 shots, `expect Z0 Z1` prints an
expectation value. Type `help` for the rest.

Set **CLIQ › Run: Extra Args** to add flags such as `--seed 7` to every run.
