# CLIQ Quantum Computing Simulator

## Quick Start

### Linux/macOS
```bash
./cliq-run --skip-config your_program.cliq
```

### Windows
```cmd
cliq-run.bat --skip-config your_program.cliq
```

### Direct Java Execution
```bash
java -jar cliq-cli.jar --skip-config your_program.cliq
```

## What's Included

- **cliq-cli.jar**: Main CLIQ application
- **julia/**: Complete Julia integration with all required libraries
- **cliq-run** / **cliq-run.bat**: Launcher scripts that handle Julia setup automatically
- **test.cliq**: Example quantum circuit program

## Example Usage

The `test.cliq` file contains a simple 10-qubit quantum circuit:

```cliq
DEFINE q = 10
H [range(q)]
Rx(pi/4) [range(q)]
```

Run it with:
```bash
./cliq-run --skip-config test.cliq
```

## Requirements

- Java 8 or higher
- Julia 1.9+ (automatically detected if installed)
- The application works with Java backend even if Julia is not available

## Features

- **Hybrid Architecture**: Java backend with optional Julia high-performance acceleration
- **Automatic Julia Detection**: No manual configuration required
- **Multiple Execution Modes**: Default Java, Fast Julia, and Fast GPU modes
- **Complete CLIQ Language Support**: All quantum gates and operations

## Command Line Options

- `--skip-config`: Skip interactive configuration setup
- `--mode <mode>`: Choose execution mode (default, fast, fast_gpu)
- `--multi-pass`: Enable experimental multi-pass compilation

For more details, see the full manual.