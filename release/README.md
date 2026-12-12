# CLIQ Quantum Computing Simulator

CLIQ is a single native program written in Rust. It needs no Java or other runtime.

## Quick Start

### Linux/macOS
```bash
./cliq-run your_program.cliq
```

### Windows
```cmd
cliq-run.bat your_program.cliq
```

If `bin/` holds no prebuilt binary yet, the launcher builds one first with `build.sh` / `build.bat`, which needs Rust (https://rustup.rs). To install a `cliq` command you can use from any folder, see README-SETUP.md.

## What's Included

- **build.sh** / **build.bat**: build the `cliq` binary from source into `bin/`
- **cliq-run** / **cliq-run.bat**: run CLIQ from this folder
- **setup.sh** / **setup.bat**: install the `cliq` command
- **test.cliq** and the other `.cliq` files: example circuits

## Example Usage

The `test.cliq` file flips a quantum coin until it lands on 0: it puts qubit 0 in a 50/50 mix
and measures it, and while the result is 1 it does that again.

```cliq
H [0]
MEASURE [0]

While [0] == 1:
	H [0]
	MEASURE [0]
endwhile
```

The other samples: `bell_test.cliq` builds a Bell pair with a `DEFINE` and a `MACRO`;
`simple_test.cliq`, `bell_test_color.cliq` and `test_color.cliq` build a Bell pair and measure
both qubits; `test_while_measure.cliq` shows a `while` loop whose condition never changes, so it
stops at the 10,000-round limit.

Run it with:
```bash
./cliq-run test.cliq
```

## Command Line

```
cliq <file.cliq | file.qasm> [options]
```

- no option: open the circuit in the interactive `cliq>` prompt
- `--vqe`: run in Variational Quantum Eigensolver mode (the circuit needs `@` parameters)
- `--json`, `--expect`, `--shots`, `--density`, `--backend stabilizer|mps`, `--to-qasm`: one-shot runs
  (`cliq --help` lists every option and command, including `cliq run FILE --device ...` for real hardware)
- `--skip-config`: accepted and ignored, for older scripts

Circuits of up to 24 qubits run on the state vector simulator (more with the stabilizer and MPS
backends). For everything else, see `cliq --help` and the
[Walkthrough](https://github.com/7Abdoman7/CLIQLang/blob/main/docs/WALKTHROUGH.md).
