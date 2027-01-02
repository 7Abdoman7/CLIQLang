# The CLIQ Walkthrough

### A friendly, step-by-step guide to programming a (pretend) quantum computer

This guide teaches you everything CLIQ can do, one small step at a time. You do not need to
know any quantum physics before you start. If you can follow a recipe and type commands into a
terminal, you can follow this guide.

Every example in this guide is a real file in [`docs/examples/`](examples/), and every output
you see was produced by actually running CLIQ on that file. When an output depends on luck
(quantum measurements are random!), the guide tells you how to get exactly the same luck on
your computer.

You can also read this guide at [cliqlang.org](https://cliqlang.org/#/walkthrough), where you can edit and run the circuits
in the page.

---

## Table of contents

1. [What is CLIQ?](#1-what-is-cliq)
2. [Quantum ideas in plain words](#2-quantum-ideas-in-plain-words)
3. [Getting CLIQ onto your computer](#3-getting-cliq-onto-your-computer)
4. [Your first program](#4-your-first-program)
5. [Reading CLIQ's output](#5-reading-cliqs-output)
6. [The CLIQ prompt: every command](#6-the-cliq-prompt-every-command)
7. [The CLIQ language: gates](#7-the-cliq-language-gates)
8. [Measuring, and making decisions](#8-measuring-and-making-decisions)
9. [Loops](#9-loops)
10. [Names and recipes: DEFINE, MACRO, WITH](#10-names-and-recipes-define-macro-with)
11. [Make your own gates: MATRIX](#11-make-your-own-gates-matrix)
12. [Ask a question: ORACLE](#12-ask-a-question-oracle)
13. [A shaky computer: NOISE](#13-a-shaky-computer-noise)
14. [Finding the lowest energy: VQE mode](#14-finding-the-lowest-energy-vqe-mode)
15. [When things go wrong: errors and warnings](#15-when-things-go-wrong-errors-and-warnings)
16. [Big projects: complete examples](#16-big-projects-complete-examples)
17. [Working with other tools: OpenQASM and JSON](#17-working-with-other-tools-openqasm-and-json)
18. [Editors, Python, and the guide book](#18-editors-python-and-the-guide-book)
19. [Real quantum hardware](#19-real-quantum-hardware)
20. [Tips, tricks and things to know](#20-tips-tricks-and-things-to-know)
21. [Cheat sheet](#21-cheat-sheet)

---

## 1. What is CLIQ?

CLIQ is two things at once:

* **A small programming language** for writing *quantum circuits*. A quantum circuit is a list
  of instructions for a quantum computer, like "flip this qubit" or "measure that one".
* **A simulator**: a normal program that *pretends* to be a quantum computer. It runs your
  circuit on your own laptop and shows you exactly what is happening inside, step by step.
  A real quantum computer can never show you its insides, so a simulator is a great way to
  learn.

CLIQ is written in the Rust programming language. It is one single program called `cliq`. You
give it a file that ends in `.cliq`, and it opens an interactive prompt where you can step
through your circuit, run it many times, draw it and more.

CLIQ can also run in a special **VQE mode**, where the computer *tunes* the circuit by itself to
find the lowest energy of a tiny physics problem. We will get there in chapter 14.

---

## 2. Quantum ideas in plain words

You only need six ideas. Keep this page handy; the rest of the guide uses these words.

**Bit.** A normal computer stores everything as bits. A bit is either `0` or `1`, like a light
switch that is off or on.

**Qubit.** A *quantum bit*. Before you look at it, a qubit can be in a mix of `0` and `1` at
the same time. This mix is called a **superposition**. Think of a coin spinning in the air: it
is not heads or tails yet.

**Measuring.** When you look at (measure) a qubit, the spinning coin lands. You always get a
plain `0` or `1`. Which one you get is random, but the mix decides the chances. A qubit that
is "half 0, half 1" lands on each side 50% of the time.

**Gate.** An instruction that changes qubits, like "turn the coin over" or "start the coin
spinning". A circuit is just a list of gates.

**Amplitude and probability.** Inside the simulator, each possible answer (like `00` or `11`)
has a number called its **amplitude**. Squaring the size of the amplitude gives the
**probability**, the chance of getting that answer when you measure. For example, an amplitude
of `0.7071` gives `0.7071 × 0.7071 = 0.5`, so a 50% chance. Amplitudes can be negative, and can
even contain the letter `i` (a so-called *complex number*). You do not need to understand `i`
for this guide. Just remember: **the probability `P` is what tells you the chances.** The sign
or the `i` is a hidden "direction" that matters when gates make amplitudes add up or cancel out.

**Entanglement.** Two qubits can be linked so that they always land the same way, even though
each one on its own is random. It is like two magic coins: flip them, and whatever one shows,
the other shows too. We will make such a pair in chapter 4.

### How CLIQ writes a state

CLIQ writes a possible answer as `|0110⟩`. Read the digits from left to right: the **first
digit is qubit 0**, the second digit is qubit 1, and so on. So `|10⟩` means "qubit 0 is 1 and
qubit 1 is 0". CLIQ numbers qubits starting from 0, not 1.

The full list of answers with their amplitudes is called the **state vector**. CLIQ only prints
the answers that have a chance bigger than zero.

---

## 3. Getting CLIQ onto your computer

**The quick way: download it.** You do not need Rust. Every
[release](https://github.com/7Abdoman7/CLIQLang/releases/latest) has a ready-made program for Linux,
macOS and Windows (64-bit). Download the archive for your computer:

| Your computer | File |
|---|---|
| Linux (x86_64) | `cliq-v<version>-x86_64-linux.tar.gz` |
| Mac with Apple Silicon (M1 or newer) | `cliq-v<version>-aarch64-macos.tar.gz` |
| Mac with Intel | `cliq-v<version>-x86_64-macos.tar.gz` |
| Windows (x86_64) | `cliq-v<version>-x86_64-windows.zip` |

On Linux or a Mac, open a terminal in the folder you downloaded it to:

```bash
tar xzf cliq-v*.tar.gz
mkdir -p ~/.local/bin
install -m 755 cliq-*/cliq ~/.local/bin/cliq
```

If a Mac refuses to open it, run `xattr -d com.apple.quarantine ~/.local/bin/cliq` once. If the
terminal says `cliq: command not found`, `~/.local/bin` is not on your PATH yet: section 3.4 shows the
line to add. On Windows, unzip the file and put `cliq.exe` in a folder on your PATH.

Now go to chapter 4, or keep reading to build CLIQ yourself. To try it with nothing installed, use the
[playground](https://cliqlang.org/playground/).

### 3.1 What you need

CLIQ's source code is in `my-maven-project/rust/app`. To turn it into a program you need
**Rust**, which you can get for free from <https://rustup.rs>. After installing it, check that
it works:

```bash
cargo --version
```

(The folder is still called `my-maven-project` for historical reasons. There is no Java or
Maven anymore: CLIQ is pure Rust and needs nothing else to run.)

### 3.2 Build CLIQ

All the ready-to-use scripts live in the `release/` folder. Open a terminal in the CLIQ folder
and run the build script:

```bash
cd release
./build.sh
```

The first build downloads nothing (CLIQ has no outside libraries) and takes under a minute. At
the end you will see a line like this (this is a real run; it was fast because the program was
already built):

```text
$ ./build.sh
    Finished `release` profile [optimized] target(s) in 0.00s
Built /home/you/CLIQ/release/bin/cliq
```

The finished program is now at `release/bin/cliq`.

On **Windows**, double-click or run `build.bat` instead. It does the same thing and creates
`release\bin\cliq.exe`. (The Windows scripts were not run for this guide, because it was
written on Linux.)

### 3.3 Run CLIQ without installing it

The `cliq-run` launcher runs CLIQ straight from the `release/` folder. If `bin/cliq` does not
exist yet, it builds it first:

```bash
./cliq-run bell_test.cliq
```

On Windows: `cliq-run.bat bell_test.cliq`.

### 3.4 Install a `cliq` command you can use anywhere

The setup script copies the program to a permanent place and creates a `cliq` command:

* **Linux, just for you (no password needed):** `./setup.sh` installs to `~/.local/share/cliq`
  and makes the command `~/.local/bin/cliq`.
* **Linux, for everyone on the computer:** `sudo ./setup.sh` installs to `/opt/cliq` and makes
  the command `/usr/local/bin/cliq`.
* **Windows:** right-click `setup.bat` and choose "Run as administrator". It installs to
  `C:\Program Files\CLIQ` and adds that folder to your PATH.

Here is a real run of the user install (done in a test home folder, so the paths say
`/home/you`):

```text
$ ./setup.sh
CLIQ Setup Script for Linux
============================
WARNING: /home/you/.local/bin is not in your PATH
Add the following line to your ~/.bashrc or ~/.zshrc:
export PATH="$PATH:/home/you/.local/bin"

Installing CLIQ to: /home/you/.local/share/cliq

Installation completed successfully!

Installation details:
  Mode: user
  Directory: /home/you/.local/share/cliq
  Command: /home/you/.local/bin/cliq

IMPORTANT: Add /home/you/.local/bin to your PATH:
  echo 'export PATH="$PATH:/home/you/.local/bin"' >> ~/.bashrc
  source ~/.bashrc

You can now use CLIQ from anywhere:
  cliq "your-file.cliq"
```

If you see the `WARNING ... is not in your PATH` lines, do what they say: add the `export`
line to your `~/.bashrc` (or `~/.zshrc`), then open a new terminal. After that you can type
`cliq` from any folder.

To **uninstall** the user install, delete two things:

```bash
rm -rf ~/.local/share/cliq
rm ~/.local/bin/cliq
```

(For a system install: `sudo rm -rf /opt/cliq` and `sudo rm /usr/local/bin/cliq`.)

### 3.5 The command line

The whole command line is short:

```text
cliq <file.cliq> [--vqe]
```

* `<file.cliq>` is your circuit file.
* `--vqe` switches on VQE mode (chapter 14).
* `--skip-config` is accepted and ignored. It only exists so that very old scripts that used
  it still work.

CLIQ can also open OpenQASM files (`cliq bell.qasm`), convert between CLIQ and OpenQASM
(`--to-qasm`, `--to-qasm2`, `--to-cliq`) and print results as JSON for other programs
(`--json`). Chapter 17 explains these, `cliq draw <file>` (chapter 6) prints the picture of a
circuit and stops, and `cliq --help` lists every option.

If you forget the file, CLIQ tells you how to use it:

```text
$ cliq
Usage: cliq <file.cliq> [--vqe]
  --vqe : Run in Variational Quantum Eigensolver mode
(exit code 1)
```

An **exit code** is a number a program gives back when it finishes: `0` means "all good", and
anything else means "something went wrong". Scripts can check it.

### 3.6 For developers: run the tests

CLIQ has built-in tests. From the `my-maven-project/rust/app` folder:

```text
$ cargo test --release
...
test result: ok. 205 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.30s
...
```

The run prints one `test result` line per test file (the unit tests, then the integration tests
for the backends, the docs, the hardware commands, the language server and so on); every one
should say `ok`. The recorded end-to-end cases are replayed separately, as the README explains.

---

## 4. Your first program

### 4.1 A quantum coin

Make a file called `01-coin.cliq` with this inside:

```cliq
# My first CLIQ program: a quantum coin
H [0]
```

* Lines that start with `#` are **comments**: notes for humans. CLIQ ignores them. You can
  also put a comment at the end of a line, like `H [0]   # flip the coin`.
* `H [0]` means "apply the **H** gate (the Hadamard gate) to qubit 0". The H gate is the
  "start the coin spinning" gate: it turns a plain `0` into a perfect 50/50 mix.

Start CLIQ with the file:

```bash
cliq 01-coin.cliq
```

CLIQ shows the `cliq>` prompt and waits for you to type a command. Type `f` (short for
*forward*) and press Enter to apply the next gate. Then type `exit`:

```text
$ cliq 01-coin.cliq

cliq> f
--> Applying Step 1/1: L2: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

The two answers `|0⟩` and `|1⟩` each have `P = 0.500000`: a perfect 50/50 coin. Every qubit
starts as `0`, which is why you did not need to set it up.

### 4.2 Two coins that always agree

Now let's make the magic coins from chapter 2, a **Bell pair**:

```cliq
# Two qubits that always agree (a "Bell pair")
H [0]
X [0] [1]
```

`X [0] [1]` is a gate with **two lists**. The first list holds the **control** qubits, the
second holds the **target** qubits. It means: "flip qubit 1, *but only if* qubit 0 is 1". This
"controlled NOT" is how qubits get entangled. Step through it:

```text
$ cliq 02-bell.cliq

cliq> f
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> f
--> Applying Step 2/2: L3: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

After the last step only `|00⟩` and `|11⟩` are left. The two qubits are random, but they
always agree. Let's check by running the circuit 1000 times. `run 1000` measures all qubits at
the end of each run and counts the results:

```text
$ cliq 02-bell.cliq

cliq> run 1000
Shots: 1000
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  11         503      0.503000
  00         497      0.497000

cliq> exit
Exiting.
```

About half `00`, about half `11`, and never `01` or `10`. That is entanglement!

---

## 5. Reading CLIQ's output

Look at this line from the Bell example again:

```text
--> Applying Step 2/2: L3: X C[0] T[1]
```

* `Step 2/2`: this is the 2nd step out of 2.
* `L3`: the gate came from **line 3** of your file. Comment lines and empty lines count too:
  line 1 of `02-bell.cliq` is the comment, so `X [0] [1]` is on line 3.
* `X C[0] T[1]`: the gate is `X`, its controls are `[0]` and its targets are `[1]`.
  `C[]` means "no controls".

And this line:

```text
  |11⟩ : 0.7071 (P = 0.500000)
```

* `|11⟩`: the answer "qubit 0 is 1, qubit 1 is 1".
* `0.7071`: the amplitude. (`0.7071` is the same as 1 ÷ √2.)
* `P = 0.500000`: a 50% chance of getting this answer when measuring.

**How many qubits?** CLIQ counts them for you: it is the highest qubit number used in the file,
plus one. A file that uses qubits 0 and 3 has 4 qubits. CLIQ can simulate **up to 24 qubits** (the `stabilizer` and `mps` backends of 17.5 go further).
A wider circuit, up to 1024 qubits, can still be drawn and put on a chip: see "Wider than 24
qubits" in chapter 6.

---

## 6. The CLIQ prompt: every command

When CLIQ shows `cliq>`, you can type any of these commands. Commands do not care about capital
letters (`RUN` works like `run`).

| Command | Short | What it does |
|---|---|---|
| `forward` | `f` | Apply the next gate and show the new state. |
| `backward` | `b` | Undo the last gate and show the state before it (up to 19 qubits). |
| `state` | | Show which step you are on and the current state. |
| `reset` | `r` | Go back to the start: every qubit is 0 again. |
| `run` | | Run every remaining gate, showing each step. |
| `run <shots>` | | Run the whole circuit from the start `<shots>` times, measure everything each time, and print a table of results. |
| `frun` | | "Fast run": run every remaining gate quietly, from the step you are on. |
| `rrun` | | Reset, then `run` from the beginning. |
| `show <qubits>` | | Show the chances for only some qubits, like `show 0` or `show 0,2`. |
| `draw` | `draw 60` | Draw the whole circuit as a picture made of text (optionally this many characters wide). |
| `map` | | For a circuit with a chip: the qubits on it and the SWAPs it costs (19.9). Also `map 0 3`, `map auto`, `map save`. |
| `recompile` | | Re-read your file (after you edited it) and start over. |
| `help` | | List the commands. |
| `exit` / `quit` | | Leave CLIQ. |

The sessions below use the files in `docs/examples/`, mostly the Bell pair `02-bell.cliq`.
Open a terminal in that folder to follow along.

### `help`

```text
$ cliq 02-bell.cliq

cliq> help
Available commands:
  forward (f)   - Apply the next gate and show the new state.
  backward (b)  - Revert the last gate and show the previous state.
  reset (r)     - Reset the circuit to its initial |0...0> state.
  state         - Show the current step index and state vector.
  run           - Run all gates from the current step to the end.
  run <shots>   - Run full circuit from start, measure all qubits, show counts.
  show <qubits> - Show marginal probabilities over selected qubits (e.g., 'show 0' or 'show 0,2').
  expect <obs>  - Expectation value of a Pauli sum in the current state (e.g., 'expect Z0 Z1 + 0.5*X0').
  frun          - Run all gates to final state (no intermediate steps).
  rrun          - Reset, then run all gates from the start.
  recompile     - Reload and restart CLIQ with the same file.
  draw [width]  - Draw the whole circuit, wrapped to the width.

Quantum hardware (type 'hardware' for a first run):
  login <provider>                         - Save credentials for ibm, ionq or braket.
  devices [provider]                       - List the quantum computers you can use.
  device <name>                            - Choose one, for example 'device ionq:simulator' (free).
  run <shots> hardware                     - Run the circuit on the chosen device (asks first).
  run <shots> on <name>                    - Run on a named device, for example 'run 1000 on ionq:simulator'.
  preflight [shots]                        - Check the circuit for the chosen device; nothing is sent.
  estimate | stats | explain | tokens      - Cost and time, statistics, a walk-through, the lexer tokens.
  job status|results|wait|cancel <id|last> - Follow a submitted job. Also: jobs
  hardware                                 - Show what is set up and a first run, step by step.

  exit / quit   - Exit the application.
  help          - Show this help message.

cliq> exit
Exiting.
```

Chapter 19 explains the hardware commands. You do not need them to learn CLIQ.

### `forward` (`f`), `backward` (`b`) and `state`

`f` moves one gate forward. `b` takes the last gate back, like an undo button. `state` shows
where you are without changing anything:

```text
$ cliq 02-bell.cliq

cliq> f
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> f
--> Applying Step 2/2: L3: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> b
<-- Reverting Step 2: L3: X C[0] T[1]
Restored State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> state
Current step: 2/2
Next operation: L3: X C[0] T[1]
State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

Notice `Current step: 2/2` and `Next operation: L3 ...` after going back: step 2 is the step
that will run *next*. If you press `b` at the very start, CLIQ says
`Already at the start of the circuit.`, and pressing `f` after the end says
`End of circuit reached.`

`b` takes back everything the step did, not only the state. It also takes back the results that
a `MEASURE` wrote down, and the last round of a `while` loop (chapter 8 explains both). So when
you step back over an `if` and forward again, the `if` makes the same choice. Only luck is not
kept: when you step forward over a `MEASURE` again, CLIQ draws a new result, which may be
different.

To go back, CLIQ has to remember the state from before each step, and every extra qubit doubles
the size of a state. So there is a limit:

* **Up to 19 qubits** the remembered states take at most 1 GB of memory. That is enough for the
  last 128 steps at 19 qubits, the last 1,024 at 16, and thousands in smaller circuits. If you go
  back further than that, `b` says
  `Cannot step back further: at 19 qubits CLIQ keeps the last 128 states. Type 'reset' to start again.`
* **From 20 qubits up** CLIQ remembers no states. `b` changes nothing and says
  `Cannot step back: from 20 qubits up CLIQ keeps no earlier states. Type 'reset' to start again.`

### `reset` (`r`)

```text
$ cliq 02-bell.cliq

cliq> f
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> reset
Circuit reset to initial state.
  |00⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

### `run`: all the remaining gates, one by one

```text
$ cliq 06-ranges.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/2: L1: H C[] T[range(3)]
New State Vector:
  |00000⟩ : 0.3536 (P = 0.125000)
  |00100⟩ : 0.3536 (P = 0.125000)
  |01000⟩ : 0.3536 (P = 0.125000)
  |01100⟩ : 0.3536 (P = 0.125000)
  |10000⟩ : 0.3536 (P = 0.125000)
  |10100⟩ : 0.3536 (P = 0.125000)
  |11000⟩ : 0.3536 (P = 0.125000)
  |11100⟩ : 0.3536 (P = 0.125000)
--> Applying Step 2/2: L2: X C[] T[range(3,5)]
New State Vector:
  |00011⟩ : 0.3536 (P = 0.125000)
  |00111⟩ : 0.3536 (P = 0.125000)
  |01011⟩ : 0.3536 (P = 0.125000)
  |01111⟩ : 0.3536 (P = 0.125000)
  |10011⟩ : 0.3536 (P = 0.125000)
  |10111⟩ : 0.3536 (P = 0.125000)
  |11011⟩ : 0.3536 (P = 0.125000)
  |11111⟩ : 0.3536 (P = 0.125000)
Final State Vector:
  |00011⟩ : 0.3536 (P = 0.125000)
  |00111⟩ : 0.3536 (P = 0.125000)
  |01011⟩ : 0.3536 (P = 0.125000)
  |01111⟩ : 0.3536 (P = 0.125000)
  |10011⟩ : 0.3536 (P = 0.125000)
  |10111⟩ : 0.3536 (P = 0.125000)
  |11011⟩ : 0.3536 (P = 0.125000)
  |11111⟩ : 0.3536 (P = 0.125000)

cliq> exit
Exiting.
```

### `frun` and then `state`: the quick way

`frun` runs all the gates that are left, from the step you are on to the end, without printing
each step. It only prints how long it took (in milliseconds, thousandths of a second). Use
`state` afterwards to see the answer:

```text
$ cliq 02-bell.cliq

cliq> frun
Time elapsed: 0.004 ms (0.000 s)

cliq> state
Current step: 3/2
At end of circuit.
State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

(`Current step: 3/2` just means "past the end". The time will be different on your computer.)

You can start with a few `f` and finish with `frun`. After `frun`, `b` undoes the last step, and
not the whole run. A step is one gate, or one `while` loop (chapter 8): after `frun`, `b` takes the
whole loop back in one go, and after `run` it takes back one round at a time.

### `rrun`: reset and run again

Handy after you have been stepping around: it starts over and runs everything, showing each
step. It prints exactly what `reset` followed by `run` would print.

### `run <shots>`: the experiment table

A real quantum computer cannot show you amplitudes. All it can do is run a circuit many times
and count the measurements. `run <shots>` does that. It always starts from the beginning and
does **not** change where you are in the step-by-step view.

```text
$ cliq 27-random-number.cliq

cliq> run 800
Shots: 800
Qubits: 3
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  110         108      0.135000
  101         106      0.132500
  010         106      0.132500
  000         105      0.131250
  111         100      0.125000
  100          95      0.118750
  011          90      0.112500
  001          90      0.112500

cliq> exit
Exiting.
```

This file (`27-random-number.cliq`) puts three qubits into 50/50 and measures them, so each of
the 8 numbers from `000` to `111` (0 to 7 in binary) comes up about 100 times out of 800. That
is a quantum random number generator.

**Do you get the same table twice?** That depends on the circuit:

* **It measures something itself**, like this one. A `MEASURE` inside an `if` or a `while`
  counts too. Each time you ask, the counts are a little different. To get the same table every
  time, set `CLIQ_SEED` (see [chapter 20](#20-tips-tricks-and-things-to-know)).
* **It has no `MEASURE` at all**, like the Bell pair. From 11 to 999 shots, you get the same
  table each time you open the file and ask for the same number of shots. With fewer or more
  shots the table changes, unless `CLIQ_SEED` is set.
* **It has `NOISE` lines.** You get the same table every time, and `CLIQ_SEED` chooses which
  one ([chapter 13](#13-a-shaky-computer-noise)).

If you type something that is not a positive whole number, CLIQ complains politely:

```text
$ cliq 02-bell.cliq

cliq> run 0
Shots must be a positive integer.

cliq> run abc
Invalid shots number. Usage: run <shots>

cliq> exit
Exiting.
```

### `show <qubits>`: look at only some qubits

`show` adds up the chances for just the qubits you name, using the current state (it does not
measure anything). Run the circuit first:

```text
$ cliq 25-ghz.cliq
Defined: N = 4
Defined Macro: LINK

cliq> frun
Time elapsed: 0.009 ms (0.000 s)

cliq> show 0
|0> 0.500000
|1> 0.500000

cliq> show 0,3
|00> 0.500000
|11> 0.500000

cliq> show 7
Invalid qubit index: 7. Valid range: 0..3
Usage: show <qubitIndices>. Examples: 'show 0' or 'show 0,2'. Qubit indices are 0-based (leftmost qubit is 0).

cliq> exit
Exiting.
```

`show 0,3` lists qubit 0 first, then qubit 3. Asking for a qubit that does not exist gives a
helpful message.

### `expect <observable>`: the average of a measurement

`show` gives chances. `expect` gives one number: the **expectation value** of an
*observable*, which is the average you would get if you measured it many, many times, worked
out exactly from the current state. Observables are written with the Pauli letters `X`, `Y` and
`Z`, the same way as a VQE Hamiltonian (chapter 14.3):

* `Z0` is +1 when qubit 0 is `|0⟩` and −1 when it is `|1⟩`, so `<Z0>` goes from −1 to +1.
* `Z0 Z3` (or `Z0*Z3`) multiplies the two: +1 when the qubits agree, −1 when they disagree.
* `X0` and `Y0` ask the same question in the other two directions (`|+⟩` gives `<X0> = 1`).
* A sum with numbers in front, such as `Z0 Z3 + 0.5*X0`, adds the parts up. A number alone is a
  constant.
* A **compact string** has one letter per qubit, qubit 0 first: in a 4-qubit circuit `ZZZZ` is
  `Z0 Z1 Z2 Z3`, and `ZIIZ` is `Z0 Z3` (`I` means "nothing on this qubit").

```text
$ cliq 25-ghz.cliq
Defined: N = 4
Defined Macro: LINK

cliq> frun
Time elapsed: 0.007 ms (0.000 s)

cliq> expect ZZZZ
<ZZZZ> = 1

cliq> expect Z0 Z3 + 0.5*X0
<Z0 Z3 + 0.5*X0> = 1
        +1 * <Z0 Z3> = 1
      +0.5 * <X0>    = 0

cliq> expect XXXX
<XXXX> = 1

cliq> exit
Exiting.
```

The GHZ state's qubits always agree, so every `Z` pair gives +1, while a single `<X0>` is 0.
With more than one part, `expect` also lists each part's value. The Pauli letters must be
capitals. `expect` reads the state as it is right now, like `show`, so try it after `f` to
watch a value change gate by gate. To get the same numbers from the command line, use
`--expect` (chapter 17.4).

### `draw`: a picture of your circuit

```text
$ cliq 05-controls.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: X C[] T[0,1]
New State Vector:
  |1100⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/3: L3: X C[0,1] T[2]
New State Vector:
  |1110⟩ : 1.000 (P = 1.000000)
--> Applying Step 3/3: L4: SWAP C[] T[2,3]
New State Vector:
  |1101⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |1101⟩ : 1.000 (P = 1.000000)

cliq> draw
Circuit: 4 qubits, 3 steps (all applied)

       1    2    3
q0 ───┤X├───●─────────
            │
q1 ───┤X├───●─────────
            │
q2 ─────────⊕────×────
                 │
q3 ──────────────×────

Legend: ● control   ⊕ NOT target   × swap

cliq> exit
Exiting.
```

How to read the picture:

* Each line (`q0`, `q1`, ...) is one qubit. Time goes from left to right.
* The numbers on top are the step numbers, the same ones `f` and `run` print.
* `┤X├`, `┤H├`, `┤Rx(pi/2)├` are gates. `┤M├` is a measurement.
* `●` is a control. A line `│` joins it to what it controls: `⊕` is the target of a controlled
  NOT (CNOT), a box is any other controlled gate. Where the line crosses a qubit it does not
  touch, you see `┼`.
* `×` marks the two qubits of a `SWAP`.
* A gate you made with `MATRIX` that works on several qubits at once is one tall box.
* `┆` marks the start and `end` of an `if` or `while` block (its condition is written on top),
  and `break` / `continue`. `┊` marks each round of a `for` loop (`i=0`, `i=1`, ... on top).
* `draw` always shows the **whole** circuit. Steps that have not been applied yet sit on a
  dotted wire `┄`. The first line tells you how far you are, for example
  `(1 applied, dotted from step 2)`.

In a terminal the picture is in colour: each kind of gate has its own colour, and steps not yet
applied are dimmed. When the output goes to a file or another program, or when the `NO_COLOR`
variable is set, it is plain text. `CLIQ_COLOR=always` or `CLIQ_COLOR=never` forces it.

Long circuits are cut into pieces that fit the width of your terminal and continue underneath.
`»` at the end of a line and `«` at the start of the next piece show where it continues, and
every piece repeats the qubit names. Type `draw 60` to choose the width yourself, or set
`CLIQ_DRAW_WIDTH` (or `COLUMNS`) before starting CLIQ, for example
`CLIQ_DRAW_WIDTH=60 cliq file.cliq`. This is the Grover circuit of chapter 16 drawn 60
characters wide, before any step has run:

```text
$ cliq 24-grover.cliq
Defined: SECRET = 3

cliq> draw 60
Circuit: 3 qubits, 11 steps (none applied yet, dotted)

       1    2    3    4    5    6    7    8    9    10
q0 ┄┄┄┄┄┄┄┄┄┄┄┄┄┤H├┄┄┄●┄┄┄┤H├┄┄┤X├┄┄┄┄┄┄┄┄●┄┄┄┄┄┄┄┄┤X├┄┄»
                      │                   │
q1 ┄┄┄┄┄┄┄┄┄┄┄┄┄┤H├┄┄┄●┄┄┄┤H├┄┄┤X├┄┄┤H├┄┄┄⊕┄┄┄┤H├┄┄┤X├┄┄»
                      │
q2 ┄┄┄┤X├┄┄┤H├┄┄┄┄┄┄┄┄⊕┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄»

       11
q0 «┄┄┤H├┄┄┄

q1 «┄┄┤H├┄┄┄

q2 «┄┄┄┄┄┄┄┄

Legend: ● control   ⊕ NOT target   ┄ not applied yet

cliq> exit
Exiting.
```

**Without the prompt.** `cliq draw FILE` prints the same picture, every step solid, and stops.
A width can follow (`cliq draw FILE 60`), and `--chip` and `--map` (19.9) draw the routing SWAPs:

```text
$ cliq draw 02-bell.cliq
Circuit: 2 qubits, 2 steps (all applied)

       1    2
q0 ───┤H├───●────
            │
q1 ─────────⊕────

Legend: ● control   ⊕ NOT target
```

### Wider than 24 qubits

A circuit with more than 24 qubits has too many amplitudes to hold, but you can still look at
it and place it on a chip. This one has 31 qubits:

```cliq stabilizer
H [0]
for q [range(30)]:
    X [q] [q+1]
endfor
```

Save it as `ghz31.cliq`. CLIQ opens the prompt and says once that there is no state:

```text
$ cliq ghz31.cliq
This circuit uses 31 qubits: above 24 the state is not simulated. draw, f, b, map and the hardware commands work; for results run cliq FILE --backend stabilizer --json (Clifford gates) or --backend mps --json.

cliq> f
--> Step 1/61: L1: H C[] T[0]

cliq> state
'state' needs the state, which is not simulated above 24 qubits: use cliq FILE --backend stabilizer --json or --backend mps --json.

cliq> exit
Exiting.
```

`draw`, `f`, `b`, `reset`, `map`, `help`, `exit` and the hardware commands work, and so do
`cliq draw` and `cliq map`, up to 1024 qubits (a picture of more than 24 qubits takes at most
2000 gates). `--json`, `--expect` and `--shots` still stop at 24 qubits unless you choose
`--backend stabilizer` or `--backend mps` (17.5).

### `recompile`: edit and try again without leaving

Keep CLIQ open, edit your `.cliq` file in an editor, save it, and type `recompile`. CLIQ
re-reads the file and starts fresh. In this real session the file first held only `X [0]`. It
was changed to a Bell pair, then `recompile` was typed:

```text
$ cliq live.cliq

cliq> frun
Time elapsed: 0.006 ms (0.000 s)

cliq> state
Current step: 2/1
At end of circuit.
State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> recompile
🔄 Recompiling and restarting CLIQ...
📁 File: /home/you/CLIQ/docs/examples/live.cliq

🔄 Restarting CLIQ with updated file...


cliq> frun
Time elapsed: 0.004 ms (0.000 s)

cliq> state
Current step: 3/2
At end of circuit.
State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

If the new file has a mistake, CLIQ prints the error and stops, just like when you start it.

### Typing something CLIQ does not know

```text
$ cliq 02-bell.cliq

cliq> hello
Unknown command. Type 'help' for a list of commands.

cliq> exit
Exiting.
```

### Feeding commands from a file or a pipe

CLIQ reads commands one line at a time, so you can also send them in from another program. This
is useful for scripts and for saving results:

```bash
printf 'frun\nstate\nexit\n' | cliq 02-bell.cliq
```

When the commands do not come from a real keyboard, CLIQ also prints a harmless
`WARNING: Unable to create a system terminal, creating a dumb terminal` message (on the error
output). It was kept so old test recordings still match; you can ignore it.

---

## 7. The CLIQ language: gates

A CLIQ file is a list of lines. Each line is a gate, a command like `MEASURE`, or a block like
`if`. Empty lines and `# comments` are ignored. CLIQ reads the file from top to bottom.

### 7.1 The two ways to write a gate

```text
GATE [targets]
GATE [controls] [targets]
```

* **One list** means "these are the targets, and there are no controls". `H [0]` puts an H on
  qubit 0. `X [0,1]` puts an X on qubit 0 **and** an X on qubit 1.
* **Two lists** means "controls first, then targets". The gate only acts when **all** the
  control qubits are 1. `X [0,1] [2]` flips qubit 2 only if qubits 0 and 1 are both 1 (this is
  called a *Toffoli* gate). `H [] [0]` (empty controls) is the same as `H [0]`.

A list is written in square brackets with commas: `[0]`, `[0,2]`, `[ 0, 2 ]` (spaces are fine).

### 7.2 Simple gates

| Gate | Nickname | What it does to one qubit |
|---|---|---|
| `X` | NOT | Swaps 0 and 1. |
| `H` | Hadamard | Turns 0 into a 50/50 mix (and a 50/50 mix back into 0). |
| `Y` | | Like X, plus a hidden twist of the phase (the `i`). |
| `Z` | phase flip | Leaves 0 alone, puts a minus sign on the 1 part. |
| `S` | | Quarter turn of the phase of the 1 part (multiplies it by `i`). |
| `T` | | Eighth turn of the phase of the 1 part. |
| `I` | identity | Does nothing (useful as a placeholder). |
| `U` | | Puts a minus sign on the 0 part. |
| `V` | | Puts a minus sign on everything. |
| `SWAP` | | Needs exactly **two** targets. Trades their values. |

Gate names must be written in **capital letters** (`h` is an error).

```cliq
# Simple one-qubit gates, each on its own qubit
X [0]      # NOT: 0 becomes 1
H [1]      # coin flip
Z [] [1]   # flip the sign of the 1 part (two-list form, no controls)
Y [2]      # NOT plus a twist of phase
S [3]      # quarter-turn phase (does nothing visible to a qubit that is 0)
T [3]      # eighth-turn phase
```

```text
$ cliq 03-simple-gates.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/6: L2: X C[] T[0]
New State Vector:
  |1000⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/6: L3: H C[] T[1]
New State Vector:
  |1000⟩ : 0.7071 (P = 0.500000)
  |1100⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/6: L4: Z C[] T[1]
New State Vector:
  |1000⟩ : 0.7071 (P = 0.500000)
  |1100⟩ : -0.7071 (P = 0.500000)
--> Applying Step 4/6: L5: Y C[] T[2]
New State Vector:
  |1010⟩ : 0.7071i (P = 0.500000)
  |1110⟩ : -0.7071i (P = 0.500000)
--> Applying Step 5/6: L6: S C[] T[3]
New State Vector:
  |1010⟩ : 0.7071i (P = 0.500000)
  |1110⟩ : -0.7071i (P = 0.500000)
--> Applying Step 6/6: L7: T C[] T[3]
New State Vector:
  |1010⟩ : 0.7071i (P = 0.500000)
  |1110⟩ : -0.7071i (P = 0.500000)
Final State Vector:
  |1010⟩ : 0.7071i (P = 0.500000)
  |1110⟩ : -0.7071i (P = 0.500000)

cliq> draw
Circuit: 4 qubits, 6 steps (all applied)

       1    2    3    4    5    6
q0 ───┤X├────────────────────────────

q1 ────────┤H├──┤Z├──────────────────

q2 ──────────────────┤Y├─────────────

q3 ───────────────────────┤S├──┤T├───

cliq> exit
Exiting.
```

Notice two things:

* After `Z`, the `|1100⟩` amplitude became negative (`-0.7071`) but `P` did not change. Phase
  gates change the hidden "direction", not the chances.
* `S` and `T` on qubit 3 changed nothing, because qubit 3 was `0`, and these gates only touch
  the `1` part.

### 7.3 Controls, Toffoli and SWAP

```cliq
# One list = targets. Two lists = [controls] [targets].
X [0,1]        # NOT on qubit 0 AND on qubit 1
X [0,1] [2]    # NOT on qubit 2, only if qubits 0 and 1 are both 1
SWAP [] [2,3]  # trade the values of qubits 2 and 3
```

```text
$ cliq 05-controls.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: X C[] T[0,1]
New State Vector:
  |1100⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/3: L3: X C[0,1] T[2]
New State Vector:
  |1110⟩ : 1.000 (P = 1.000000)
--> Applying Step 3/3: L4: SWAP C[] T[2,3]
New State Vector:
  |1101⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |1101⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

Step by step: both qubits 0 and 1 become 1 (`|1100⟩`). Since both controls are 1, qubit 2 flips
(`|1110⟩`). Then SWAP trades qubits 2 and 3 (`|1101⟩`).

### 7.4 Ranges

Typing `[0,1,2,3,4,5]` gets boring. A **range** counts for you:

* `range(n)` means 0, 1, ..., n−1. So `range(3)` is `0,1,2`.
* `range(a,b)` means a, a+1, ..., b−1. So `range(3,5)` is `3,4`. **The last number is not
  included.**

```cliq
H [range(3)]        # qubits 0, 1, 2
X [] [range(3,5)]   # qubits 3, 4 (the end number is not included)
```

```text
$ cliq 06-ranges.cliq

cliq> frun
Time elapsed: 0.005 ms (0.000 s)

cliq> state
Current step: 3/2
At end of circuit.
State Vector:
  |00011⟩ : 0.3536 (P = 0.125000)
  |00111⟩ : 0.3536 (P = 0.125000)
  |01011⟩ : 0.3536 (P = 0.125000)
  |01111⟩ : 0.3536 (P = 0.125000)
  |10011⟩ : 0.3536 (P = 0.125000)
  |10111⟩ : 0.3536 (P = 0.125000)
  |11011⟩ : 0.3536 (P = 0.125000)
  |11111⟩ : 0.3536 (P = 0.125000)

cliq> draw
Circuit: 5 qubits, 2 steps (all applied)

       1    2
q0 ───┤H├────────

q1 ───┤H├────────

q2 ───┤H├────────

q3 ────────┤X├───

q4 ────────┤X├───

cliq> exit
Exiting.
```

### 7.5 Rotation gates (gates with an angle)

Some gates turn a qubit by an **angle**. Angles are in **radians**: `pi` is half a turn
(180°), `pi/2` is a quarter turn (90°), `2*pi` is a full turn.

| Gate | What it does |
|---|---|
| `Rx(angle)` | Turns the qubit around the X axis. `Rx(pi)` acts like a NOT. |
| `Ry(angle)` | Turns around the Y axis. Changes the chances without adding `i`'s. `Ry(pi/2)` makes a 50/50 mix. |
| `Rz(angle)` | Turns around the Z axis. Changes only the phase, never the chances. |
| `Ph(angle)` | Multiplies the whole qubit by a phase (a "global phase"). |
| `RPh(angle)` | Phase on the 1 part only (also written `Rph`). |

Angle forms that work: a number (`0.24`, `100`), `pi`, `PI`, `pi/4`, `-pi/8`, `pi*3/4`,
`2*pi*3/4`, `pi / 4` (spaces are fine), and expressions with brackets such as `(pi/2)` or
`sqrt(2)*pi`. Forms like `1e3` (scientific notation) are not accepted.

```cliq
# Rotation gates take an angle in radians (pi = half a turn)
Rx(pi/2) [0]
Ry(pi/4) [] [1]
Rz(pi) [2]
Ph(pi/8) [3]
RPh(pi/4) [3]
```

```text
$ cliq 04-angles.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/5: L2: Rx(pi/2) C[] T[0]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1000⟩ : -0.7071i (P = 0.500000)
--> Applying Step 2/5: L3: Ry(π/4) C[] T[1]
New State Vector:
  |0000⟩ : 0.6533 (P = 0.426777)
  |0100⟩ : 0.2706 (P = 0.073223)
  |1000⟩ : -0.6533i (P = 0.426777)
  |1100⟩ : -0.2706i (P = 0.073223)
--> Applying Step 3/5: L4: Rz(pi) C[] T[2]
New State Vector:
  |0000⟩ : -0.6533i (P = 0.426777)
  |0100⟩ : -0.2706i (P = 0.073223)
  |1000⟩ : -0.6533 (P = 0.426777)
  |1100⟩ : -0.2706 (P = 0.073223)
--> Applying Step 4/5: L5: Ph(pi/8) C[] T[3]
New State Vector:
  |0000⟩ : 0.2500-0.6036i (P = 0.426777)
  |0100⟩ : 0.1036-0.2500i (P = 0.073223)
  |1000⟩ : -0.6036-0.2500i (P = 0.426777)
  |1100⟩ : -0.2500-0.1036i (P = 0.073223)
--> Applying Step 5/5: L6: RPh(pi/4) C[] T[3]
New State Vector:
  |0000⟩ : 0.2500-0.6036i (P = 0.426777)
  |0100⟩ : 0.1036-0.2500i (P = 0.073223)
  |1000⟩ : -0.6036-0.2500i (P = 0.426777)
  |1100⟩ : -0.2500-0.1036i (P = 0.073223)
Final State Vector:
  |0000⟩ : 0.2500-0.6036i (P = 0.426777)
  |0100⟩ : 0.1036-0.2500i (P = 0.073223)
  |1000⟩ : -0.6036-0.2500i (P = 0.426777)
  |1100⟩ : -0.2500-0.1036i (P = 0.073223)

cliq> draw
Circuit: 4 qubits, 5 steps (all applied)

           1          2          3          4           5
q0 ───┤Rx(pi/2)├─────────────────────────────────────────────────

q1 ───────────────┤Ry(π/4)├──────────────────────────────────────

q2 ──────────────────────────┤Rz(pi)├────────────────────────────

q3 ────────────────────────────────────┤Ph(pi/8)├──┤RPh(pi/4)├───

cliq> exit
Exiting.
```

`Ry(pi/4)` gave qubit 1 about a 14.6% chance (`0.073223 + 0.073223`) of being 1: a "loaded
coin". Rotation gates can have controls too, for example `Rz(0.24) [0,1] [2]`.

### 7.6 More standard gates

Other quantum tools (Qiskit, OpenQASM) use a few more gates. CLIQ has them too, with exactly
the same numbers as Qiskit, so a circuit gives the same result in both.

| Gate | What it does |
|---|---|
| `Sdg`, `Tdg` | Undo an `S` or a `T` (they turn the phase the other way). |
| `SX`, `SXdg` | The "square root of NOT": two `SX` in a row make one `X`. `SXdg` undoes `SX`. |
| `P(angle)` | Phase on the 1 part only, like `RPh`. `U1(angle)` is the same gate. |
| `U3(theta, phi, lambda)` | The general one-qubit gate: any one-qubit gate is a `U3` (and a phase). `U(..)` is the same gate, and `U2(phi, lambda)` is `U3(pi/2, phi, lambda)`. |
| `ISWAP` | Swaps two qubits and adds an `i` when they differ. |
| `RXX(angle)`, `RYY(angle)`, `RZZ(angle)` | Turns two qubits together. `RZZ` changes only phases. |

The two-qubit gates (`ISWAP`, `RXX`, `RYY`, `RZZ`) take **exactly two targets**. All of these
gates can have controls, like any other: `P(pi/4) [0] [1]` is a controlled phase (Qiskit's
`cp`), and a Toffoli is just `X` with two controls, `X [0,1] [2]`. In these gates `pi` is the
full-precision pi, and an angle can be any expression with numbers, `pi`, `+ - * /`, brackets,
`sqrt`, `sin`, `cos` and `exp`.

**Controlled gates by their usual names.** If you know them from Qiskit or OpenQASM, write one
flat list of qubits, controls first, and CLIQ reads it as the same gate with controls:

| You write | Same as |
|---|---|
| `CX [c,t]`, `CNOT [c,t]`, `CY`, `CZ`, `CH`, `CS`, `CT` | `X [c] [t]`, `Y`, `Z`, `H`, `S`, `T` with control `c` |
| `CCX [a,b,t]`, `TOFFOLI [a,b,t]` | `X [a,b] [t]` |
| `CCZ [a,b,t]` | `Z [a,b] [t]` |
| `CSWAP [c,a,b]`, `FREDKIN [c,a,b]` | `SWAP [c] [a,b]` |
| `CRx(angle) [c,t]`, `CRy`, `CRz`, `CP(angle) [c,t]`, `CPHASE` | `Rx(angle) [c] [t]`, `Ry`, `Rz`, `P` |

The names are not case-sensitive, they work inside `for`, `if`, `while` and macros, and a
`MATRIX:` you name `CH` yourself wins over the built-in. With two lists (`CH [0] [1]`) the line is
not an alias; write `H [0] [1]` for that.

```cliq
# The standard gates of OpenQASM (and Qiskit)
H [0]
Sdg [0]
SX [1]
U3(pi/2, 0, pi) [2]
P(pi/4) [0] [2]
ISWAP [] [0,1]
RZZ(pi/3) [] [1,2]
```

```text
$ cliq 28-standard-gates.cliq

cliq> frun
Time elapsed: 0.014 ms (0.000 s)

cliq> state
Current step: 8/7
At end of circuit.
State Vector:
  |000⟩ : 0.3415+0.09151i (P = 0.125000)
  |001⟩ : 0.09151+0.3415i (P = 0.125000)
  |010⟩ : 0.09151+0.3415i (P = 0.125000)
  |011⟩ : 0.1768+0.3062i (P = 0.125000)
  |100⟩ : 0.3415+0.09151i (P = 0.125000)
  |101⟩ : 0.09151+0.3415i (P = 0.125000)
  |110⟩ : -0.09151-0.3415i (P = 0.125000)
  |111⟩ : -0.1768-0.3062i (P = 0.125000)

cliq> draw
Circuit: 3 qubits, 7 steps (all applied)

       1     2      3           4              5        6          7
q0 ───┤H├──┤Sdg├───────────────────────────────●─────┤ISWAP├───────────────
                                               │     │     │
q1 ───────────────┤SX├─────────────────────────┼─────┤     ├──┤RZZ(π/3)├───
                                               │              │        │
q2 ─────────────────────┤U3(pi/2, 0, pi)├──┤P(π/4)├───────────┤        ├───

Legend: ● control   ┤ ├ one gate on several qubits

cliq> exit
Exiting.
```

Every probability is 1/8 here: the gates only moved phases around after the first `H`, `SX`
and `U3` spread the chances evenly.

---

## 8. Measuring, and making decisions

### 8.1 `MEASURE`

`MEASURE [qubits]` looks at the qubits in the middle of the circuit. Each measured qubit lands
on 0 or 1, and the state "collapses": the other possibilities disappear.

```cliq
H [0]
MEASURE [0]
```

```text
$ cliq 07-measure.cliq

cliq> f
--> Applying Step 1/2: L1: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)

cliq> f
--> Applying Step 2/2: L2: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

Measurements are random, so **your result may be different**. To get the same luck as this
guide, start CLIQ with the `CLIQ_SEED` setting (see [chapter 20](#20-tips-tricks-and-things-to-know)):
every example in this guide was run with `CLIQ_SEED=42`, unless it says otherwise. The noise
examples of chapter 13 were run without it.

```bash
CLIQ_SEED=42 cliq 07-measure.cliq
```

You can measure several qubits at once (`MEASURE [0,1]`) or use a range
(`MEASURE [range(3)]`).

> The old way of writing a measurement, `! [0]`, is not allowed anymore. CLIQ will tell you to
> write `MEASURE [0]` instead.

### 8.2 `if`: do something only when a measurement says so

```text
if [qubit] == value:
    gates...
endif
```

The condition checks the **last measured value** of a qubit. A qubit that was never measured
counts as 0. You can close the block with `endif` or simply `end`.

```cliq
# Flip a quantum coin. If it shows 1, also flip qubit 1.
H [0]
MEASURE [0]
if [0] == 1:
    X [1]
endif
```

```text
$ cliq 08-if.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/3: L3: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |10⟩ : 1.000 (P = 1.000000)
--> Applying Step 3/3: L4: IF [0] == 1 (1 operations)
Condition met for L4: IF [0] == 1 (1 operations)
  [if] Executing 1 operation(s) inside conditional...
    [if] -> L5: X C[] T[1]
New State Vector:
  |11⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |11⟩ : 1.000 (P = 1.000000)

cliq> draw
Circuit: 2 qubits, 3 steps (all applied)

       1    2   3 if [0] == 1 end
q0 ───┤H├──┤M├──┆─────────────┆───
                ┆             ┆
q1 ─────────────┆────────┤X├──┆───

Legend: ┤M├ measure   ┆ if/while block

cliq> exit
Exiting.
```

Qubit 0 landed on 1, so the condition was met and qubit 1 was flipped too.

### 8.3 Bigger conditions

You can compare with `==` (equal) or `!=` (not equal), and join parts with `and` / `&&`
(both must be true) or `or` / `||` (at least one must be true). Brackets `( )` group parts.

```cliq
X [0]
MEASURE [0,1]
# "and" (or &&) needs both parts true
if [0] == 1 and [1] != 1:
    H [2]
endif
# "||" (or the word or) needs at least one part true
if ([0] == 0) || ([1] == 0):
    Z [2]
endif
```

```text
$ cliq 09-conditions.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/4: L1: X C[] T[0]
New State Vector:
  |100⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/4: L2: MEASURE T[0,1]
  Measured qubit [0] = 1
  Measured qubit [1] = 0
New State Vector:
  |100⟩ : 1.000 (P = 1.000000)
--> Applying Step 3/4: L4: IF [0] == 1 and [1] != 1 (1 operations)
Condition met for L4: IF [0] == 1 and [1] != 1 (1 operations)
  [if] Executing 1 operation(s) inside conditional...
    [if] -> L5: H C[] T[2]
New State Vector:
  |100⟩ : 0.7071 (P = 0.500000)
  |101⟩ : 0.7071 (P = 0.500000)
--> Applying Step 4/4: L8: IF ([0] == 0) || ([1] == 0) (1 operations)
Condition met for L8: IF ([0] == 0) || ([1] == 0) (1 operations)
  [if] Executing 1 operation(s) inside conditional...
    [if] -> L9: Z C[] T[2]
New State Vector:
  |100⟩ : 0.7071 (P = 0.500000)
  |101⟩ : -0.7071 (P = 0.500000)
Final State Vector:
  |100⟩ : 0.7071 (P = 0.500000)
  |101⟩ : -0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

You can also put an `if` inside another `if`, or inside a `while`. Each block needs its own
`endif` (or `end`).

### 8.4 `while`: repeat as long as something is true

```text
while [qubit] == value:
    gates...
endwhile
```

```cliq
# Keep flipping the coin until it lands on 1
H [0]
MEASURE [0]
while [0] == 0:
    H [0]
    MEASURE [0]
endwhile
```

When you step with `f`, each press runs **one round** of the loop, so you can watch it go
around. When the condition is false, the next `f` leaves the loop:

```text
$ CLIQ_SEED=16 cliq 10-while.cliq

cliq> f
--> Applying Step 1/3: L2: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)

cliq> f
--> Applying Step 2/3: L3: MEASURE T[0]
  Measured qubit [0] = 0
New State Vector:
  |0⟩ : 1.000 (P = 1.000000)

cliq> f
--> Applying Step 3/3: L4: WHILE [0] == 0 (2 lines)
  [while] Iteration 1 starting...
    [while] -> L5: H C[] T[0]
    [while] -> L6: MEASURE T[0]
  Measured qubit [0] = 0
New State Vector:
  |0⟩ : 1.000 (P = 1.000000)

cliq> f
--> Applying Step 3/3: L4: WHILE [0] == 0 (2 lines)
  [while] Iteration 2 starting...
    [while] -> L5: H C[] T[0]
    [while] -> L6: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> f
--> Applying Step 3/3: L4: WHILE [0] == 0 (2 lines)
While condition false; exiting loop.
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> f
End of circuit reached.

cliq> exit
Exiting.
```

This session was run with `CLIQ_SEED=16`. The first measurement gave 0, so the loop started. In
round 1 the coin gave 0 again, so the loop went around once more. In round 2 it gave 1, so the
next `f` left the loop. `b` goes back one round at a time too, unless you used `frun`. To protect you from a loop that
never ends, CLIQ stops any `while` loop after **10,000 rounds**.

---

## 9. Loops

`for` loops repeat gates. Unlike `while`, a `for` loop is unrolled when the file is read: CLIQ
writes out every round as normal steps, so you can see each round.

### 9.1 Repeat a number of times

```text
for [count]:
    gates...
endfor
```

```cliq
# Repeat the body 3 times
for [3]:
    H [0]
endfor
```

```text
$ cliq 11-for-count.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/6: L2: [for] iteration 1/3
  [for] iteration 1/3
New State Vector:
  |0⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/6: L3: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/6: L2: [for] iteration 2/3
  [for] iteration 2/3
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)
--> Applying Step 4/6: L3: H C[] T[0]
New State Vector:
  |0⟩ : 1.000 (P = 1.000000)
--> Applying Step 5/6: L2: [for] iteration 3/3
  [for] iteration 3/3
New State Vector:
  |0⟩ : 1.000 (P = 1.000000)
--> Applying Step 6/6: L3: H C[] T[0]
New State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)
Final State Vector:
  |0⟩ : 0.7071 (P = 0.500000)
  |1⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

Each round starts with a `[for] iteration ...` step that does nothing except tell you where you
are. The labels say where a line stands in your file, so they are the same in every round: `L2`
is the `for` line and `L3` is the `H` inside it. Three H gates in a row are the same as one H
(two H's cancel out), so the final state is a 50/50 mix.

### 9.2 A loop variable

```text
for name [values]:
    gates that use name...
endfor
```

The values can be a `range(...)` or a list like `[0,2]`. A range in a `for` header can also
have a **step**: `range(0,6,2)` means 0, 2, 4. Inside the loop you can do whole-number maths in
the brackets: `[k+1]`, `[k*2]`, `[k-1]`, `[(k+1)%3]` all work.

```cliq
# A loop variable takes each value in turn
for q [range(3)]:
    H [q]
endfor

# A list of values works too
for q [0,2]:
    X [q]
end

# Step by 2, and do maths with the variable inside the brackets
for k [range(0,6,2)]:
    X [k] [k+1]
endfor
```

```text
$ cliq 12-for-variable.cliq

cliq> frun
Time elapsed: 0.009 ms (0.000 s)

cliq> state
Current step: 17/16
At end of circuit.
State Vector:
  |000000⟩ : 0.3536 (P = 0.125000)
  |001100⟩ : 0.3536 (P = 0.125000)
  |010000⟩ : 0.3536 (P = 0.125000)
  |011100⟩ : 0.3536 (P = 0.125000)
  |100000⟩ : 0.3536 (P = 0.125000)
  |101100⟩ : 0.3536 (P = 0.125000)
  |110000⟩ : 0.3536 (P = 0.125000)
  |111100⟩ : 0.3536 (P = 0.125000)

cliq> exit
Exiting.
```

First the three H gates make an 8-way mix on qubits 0 to 2. Then X flips qubits 0 and 2. The
last loop makes controlled NOTs 0→1, 2→3 and 4→5, so qubit 3 now copies qubit 2 (look at the
third and fourth digits). Qubits 4 and 5 stay 0, because control qubit 4 is 0.

A single number counts, just like `for [3]:`: `for i [3]:` gives `i` the values 0, 1, 2 (the
same as `for i [range(3)]:`). If you really want a loop that runs once with `i = 3`, write the
list with a comma: `for i [3,]:`.

Loops can be nested (a loop inside a loop). A loop can contain `if` and `while` blocks, and it
can stand inside one. Wherever a block stands, you close it with `end` or with its own word:
`endfor`, `endif` or `endwhile`.

### 9.3 `break` and `continue`

Inside a loop, two words change what happens next:

* `break` **leaves the loop** right away. The rest of the loop is skipped and CLIQ goes on with
  the line after `endfor` (or after the `while` block's `end`).
* `continue` **skips the rest of this round** and starts the next one.

On their own they would stop every round in the same place, so they usually sit inside an `if`
that looks at a measurement. This program flips a coin on qubit 0, 1, 2, ... and stops at the
first coin that shows 1:

```cliq
# Flip coins on qubits 0, 1, 2, ... and stop at the first 1
for i [range(4)]:
    H [i]
    MEASURE [i]
    if [i] == 1:
        break
    end
endfor
```

```text
$ CLIQ_SEED=16 cliq 20-break.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/16: L2: [for] i=0 (iteration 1/4)
  [for] i=0 (iteration 1/4)
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/16: L3: H C[] T[0]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1000⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/16: L4: MEASURE T[0]
  Measured qubit [0] = 0
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 4/16: L5: IF [0] == 1 (1 operations)
Condition not met for L5: IF [0] == 1 (1 operations)
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 5/16: L2: [for] i=1 (iteration 2/4)
  [for] i=1 (iteration 2/4)
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 6/16: L3: H C[] T[1]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |0100⟩ : 0.7071 (P = 0.500000)
--> Applying Step 7/16: L4: MEASURE T[1]
  Measured qubit [1] = 0
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 8/16: L5: IF [1] == 1 (1 operations)
Condition not met for L5: IF [1] == 1 (1 operations)
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 9/16: L2: [for] i=2 (iteration 3/4)
  [for] i=2 (iteration 3/4)
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 10/16: L3: H C[] T[2]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |0010⟩ : 0.7071 (P = 0.500000)
--> Applying Step 11/16: L4: MEASURE T[2]
  Measured qubit [2] = 1
New State Vector:
  |0010⟩ : 1.000 (P = 1.000000)
--> Applying Step 12/16: L5: IF [2] == 1 (1 operations)
Condition met for L5: IF [2] == 1 (1 operations)
  [if] Executing 1 operation(s) inside conditional...
    [if] -> L6: BREAK C[] T[]
  [break] Breaking out of loop
New State Vector:
  |0010⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |0010⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

With this luck the coins on qubits 0 and 1 showed 0, the coin on qubit 2 showed 1, and `break`
jumped from step 12 straight to the end, skipping steps 13 to 16. Qubit 3 was never touched. A `for` loop is
written out in full before it runs (that is why there are 16 steps), and `break` jumps over the
steps that are left. If you go `backward` after a `break`, you land on the `break` again.

`continue` skips only the rest of the current round. Here each "pair" of qubits gets a coin
flip, and the copy onto the partner is skipped when the coin shows 0:

```cliq
# For each pair, flip a coin; copy it to its partner only when it shows 1
for i [0,2]:
    H [i]
    MEASURE [i]
    if [i] == 0:
        continue
    end
    X [i] [i+1]
endfor
```

```text
$ cliq 20b-continue.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/10: L2: [for] i=0 (iteration 1/2)
  [for] i=0 (iteration 1/2)
New State Vector:
  |0000⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/10: L3: H C[] T[0]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1000⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/10: L4: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |1000⟩ : 1.000 (P = 1.000000)
--> Applying Step 4/10: L5: IF [0] == 0 (1 operations)
Condition not met for L5: IF [0] == 0 (1 operations)
New State Vector:
  |1000⟩ : 1.000 (P = 1.000000)
--> Applying Step 5/10: L8: X C[0] T[1]
New State Vector:
  |1100⟩ : 1.000 (P = 1.000000)
--> Applying Step 6/10: L2: [for] i=2 (iteration 2/2)
  [for] i=2 (iteration 2/2)
New State Vector:
  |1100⟩ : 1.000 (P = 1.000000)
--> Applying Step 7/10: L3: H C[] T[2]
New State Vector:
  |1100⟩ : 0.7071 (P = 0.500000)
  |1110⟩ : 0.7071 (P = 0.500000)
--> Applying Step 8/10: L4: MEASURE T[2]
  Measured qubit [2] = 0
New State Vector:
  |1100⟩ : 1.000 (P = 1.000000)
--> Applying Step 9/10: L5: IF [2] == 0 (1 operations)
Condition met for L5: IF [2] == 0 (1 operations)
  [if] Executing 1 operation(s) inside conditional...
    [if] -> L6: CONTINUE C[] T[]
  [continue] Continuing to next iteration
New State Vector:
  |1100⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |1100⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

The first coin showed 1, so qubit 1 copied it. The second coin showed 0, so `continue` skipped
the copy (there was no round left, so the loop ended).

Some things to know:

* `break` and `continue` work the same way inside a `while` loop: `break` ends the loop at
  once (CLIQ prints `While loop left by break.`), and `continue` starts the next round.
* In a loop inside a loop, they act on the **inner** loop only.
* A macro used inside a loop can hold them too; they act on that loop.
* Outside of any loop they do nothing: at the top of a file CLIQ prints
  `Break statement outside of loop - ignoring` and goes on.

---

## 10. Names and recipes: DEFINE, MACRO, WITH

### 10.1 `DEFINE`: give a value a name

```text
DEFINE NAME = value
```

From that line on, CLIQ replaces the word `NAME` with the value everywhere: in angles, in qubit
lists, in ranges and in conditions. Names are made of letters, digits and `_`, and start with a
letter. This makes programs easier to read and change.

```cliq
DEFINE THETA = pi/2
DEFINE N = 3
DEFINE TARGET = 2
Rx(THETA) [0]
H [range(1,N)]
X [TARGET]
```

```text
$ cliq 13-define.cliq
Defined: THETA = pi/2
Defined: N = 3
Defined: TARGET = 2

cliq> frun
Time elapsed: 0.005 ms (0.000 s)

cliq> state
Current step: 4/3
At end of circuit.
State Vector:
  |000⟩ : 0.3536 (P = 0.125000)
  |001⟩ : 0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : 0.3536 (P = 0.125000)
  |100⟩ : -0.3536i (P = 0.125000)
  |101⟩ : -0.3536i (P = 0.125000)
  |110⟩ : -0.3536i (P = 0.125000)
  |111⟩ : -0.3536i (P = 0.125000)

cliq> exit
Exiting.
```

CLIQ prints a `Defined:` line for each name when it starts. A few extra tricks:

* A value can be anything, even a range: `DEFINE QS = range(4)` then `H [QS]`.
* With a range value you can pick one item: `QS[0]` is the first, `QS[-1]` (or `QS[end]`) the
  last.
* An old style with quotes also works and can rename a gate: `DEFINE "HGate" = H`, then
  `HGate [0]`.

### 10.2 `MACRO`: a reusable recipe

A macro is a named block of lines with **parameters** (blanks to fill in). When you use it,
CLIQ pastes the block in, with your values in the blanks.

```text
MACRO NAME [param1, param2]:
    lines that use param1 and param2...
end
```

Close it with `end` or `endmacro`. Use it by writing its name and the values in brackets.

```cliq
# A macro is a recipe you can reuse
MACRO BELL [a, b]:
    H [a]
    X [a] [b]
end

BELL [0, 1]         # arguments in order
BELL [b=3, a=2]     # or by name, in any order
```

```text
$ cliq 14-macro.cliq
Defined Macro: BELL

cliq> run
Running from step 1 to end...
--> Applying Step 1/4: L3: H C[] T[0]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1000⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/4: L4: X C[0] T[1]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1100⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/4: L3: H C[] T[2]
New State Vector:
  |0000⟩ : 0.5000 (P = 0.250000)
  |0010⟩ : 0.5000 (P = 0.250000)
  |1100⟩ : 0.5000 (P = 0.250000)
  |1110⟩ : 0.5000 (P = 0.250000)
--> Applying Step 4/4: L4: X C[2] T[3]
New State Vector:
  |0000⟩ : 0.5000 (P = 0.250000)
  |0011⟩ : 0.5000 (P = 0.250000)
  |1100⟩ : 0.5000 (P = 0.250000)
  |1111⟩ : 0.5000 (P = 0.250000)
Final State Vector:
  |0000⟩ : 0.5000 (P = 0.250000)
  |0011⟩ : 0.5000 (P = 0.250000)
  |1100⟩ : 0.5000 (P = 0.250000)
  |1111⟩ : 0.5000 (P = 0.250000)

cliq> draw
Circuit: 4 qubits, 4 steps (all applied)

       1    2    3    4
q0 ───┤H├───●──────────────
            │
q1 ─────────⊕──────────────

q2 ─────────────┤H├───●────
                      │
q3 ───────────────────⊕────

Legend: ● control   ⊕ NOT target

cliq> exit
Exiting.
```

The steps show the lines of the recipe: `L3` is the `H` and `L4` is the `X` inside `MACRO BELL`,
both times. The lines that use the recipe, 7 and 8, make no steps of their own.

A mistake names a line of the recipe too, and then the line that used it. If line 7 said
`BELL [0, 0]`, CLIQ would answer:

```text
Error: Gate on line 4 uses qubit 0 more than once
  BELL was called on line 7
```

Values can be given **in order** (`BELL [0, 1]`) or **by name** (`BELL [b=3, a=2]`). A macro
body can hold loops, `if`/`while` blocks and calls to other macros.

Macro values can be whole numbers, names (like `i` or a DEFINE name), or whole-number maths
such as `BELL [i-1, i]` or `BELL [a=N+1, b=0]`. The maths counts as one value: with
`a = i-1`, a line `X [a*2]` in the macro means `(i-1)*2`.

### 10.3 `WITH`: names for just one block

`WITH` gives names that only exist until the block ends. It is like a one-time macro.

```text
WITH a=0, b=1:
    lines...
end
```

Close it with `end` or `endwith`. Values must be whole numbers. Inside the block a `WITH` name
wins over a `DEFINE` of the same name.

```cliq
# Short-lived names that only exist inside the block
WITH a=0, b=1:
    H [a]
    X [a] [b]
end
```

```text
$ cliq 15-with.cliq

cliq> frun
Time elapsed: 0.005 ms (0.000 s)

cliq> state
Current step: 3/2
At end of circuit.
State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> exit
Exiting.
```

---

## 11. Make your own gates: MATRIX

Every gate is secretly a small table of numbers, called a **matrix**. For one qubit it is a
2 × 2 table. You can invent your own gate by writing its table:

```text
MATRIX: Name = [a b, c d]
```

* Numbers in a row are separated by spaces, and rows by commas.
* The `i` of complex numbers is allowed: `0.5+0.5i`, `i`, `-i`.
* You can write maths in an entry: `1/sqrt(2)`, `cos(pi/4)`, `(1+i)/2`, `sqrt2`, `exp(...)`.
* A 2 × 2 matrix acts on **1** qubit, 4 × 4 on **2** qubits, 8 × 8 on **3** qubits. Give the
  gate exactly that many targets.
* For a matrix on several qubits, rows and columns go in the order `00, 01, 10, 11`, where the
  first digit is the lowest-numbered target.

Use your gate like a built-in one. A `MATRIX:` line can even come after the lines that use it.

```cliq
# Make your own gates from a table of numbers (a matrix)
MATRIX: MyNot  = [0 1, 1 0]
MATRIX: Half   = [1/sqrt(2) 1/sqrt(2), 1/sqrt(2) -1/sqrt(2)]
MATRIX: PhaseI = [1 0, 0 i]
MATRIX: CNOT2  = [1 0 0 0, 0 1 0 0, 0 0 0 1, 0 0 1 0]
MyNot [0]
Half [1]
PhaseI [1]
CNOT2 [] [1,2]
```

```text
$ cliq 17-matrix.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/4: L6: MyNot C[] T[0]
New State Vector:
  |100⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/4: L7: Half C[] T[1]
New State Vector:
  |100⟩ : 0.7071 (P = 0.500000)
  |110⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/4: L8: PhaseI C[] T[1]
New State Vector:
  |100⟩ : 0.7071 (P = 0.500000)
  |110⟩ : 0.7071i (P = 0.500000)
--> Applying Step 4/4: L9: CNOT2 C[] T[1,2]
New State Vector:
  |100⟩ : 0.7071 (P = 0.500000)
  |111⟩ : 0.7071i (P = 0.500000)
Final State Vector:
  |100⟩ : 0.7071 (P = 0.500000)
  |111⟩ : 0.7071i (P = 0.500000)

cliq> exit
Exiting.
```

`MyNot` behaves like X, `Half` like H, `PhaseI` like S, and `CNOT2` is a controlled NOT
written as a 4 × 4 table.

Here is a fun one: a gate that is "half a NOT". Do it twice, and you get a full NOT:

```cliq
# "Half a NOT": doing it twice is the same as one X gate
MATRIX: SqrtX = [(1+i)/2 (1-i)/2, (1-i)/2 (1+i)/2]
SqrtX [0]
SqrtX [0]
```

```text
$ cliq 18-sqrt-not.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/2: L3: SqrtX C[] T[0]
New State Vector:
  |0⟩ : 0.5000+0.5000i (P = 0.500000)
  |1⟩ : 0.5000-0.5000i (P = 0.500000)
--> Applying Step 2/2: L4: SqrtX C[] T[0]
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

> CLIQ does not check that your table is a "proper" quantum gate (one that keeps all the
> chances adding up to exactly 1, called *unitary*). A table like `[2 0, 0 1]` is accepted and
> gives nonsense such as `P = 4.000000`. If your probabilities stop adding up to 1, check your
> matrix.

Rules to remember: names of built-in gates (`X`, `H`, `SWAP`, ...) cannot be reused; names like
`I`, `U`, `V`, `Rx`, `sin` are reserved and give an error; if the same name is defined twice,
the first one wins.

---

## 12. Ask a question: ORACLE

An **oracle** is a "yes/no question box". It looks at some input qubits and flips an output
qubit when the input is one of the *marked* answers. Oracles are the heart of famous quantum
search algorithms (see Grover's search in chapter 16).

```text
ORACLE [input qubits] [output qubit] [marked states]
```

* Marked states can be ordinary numbers, like `[3]` or `[0,3]`, or binary with a `b` in front,
  like `b[01,10]`. With inputs `[0,1]`, the binary `01` means "qubit 0 is 0 and qubit 1 is 1".
* Marked states can also be a range, like `range(4)`.
* There must be exactly **one** output qubit, it must not also be an input, and there must be
  at least one input. The inputs can be listed one by one (`[0,1,2]`) or as a range
  (`[range(0,3)]`), but not both in one list. Write `ORACLE` in capitals.

CLIQ builds the oracle out of ordinary controlled-X gates, which is why it appears as several
steps and `draw` shows it with `●` and `⊕` marks.

```cliq
# Inputs are qubits 0 and 1. Flip qubit 2 when the input is 01 or 10.
H [0,1]
ORACLE [0,1] [2] b[01,10]
```

```text
$ cliq 19-oracle.cliq

cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L2: H C[] T[0,1]
New State Vector:
  |000⟩ : 0.5000 (P = 0.250000)
  |010⟩ : 0.5000 (P = 0.250000)
  |100⟩ : 0.5000 (P = 0.250000)
  |110⟩ : 0.5000 (P = 0.250000)
--> Applying Step 2/3: L3: X C[1] T[2]
New State Vector:
  |000⟩ : 0.5000 (P = 0.250000)
  |011⟩ : 0.5000 (P = 0.250000)
  |100⟩ : 0.5000 (P = 0.250000)
  |111⟩ : 0.5000 (P = 0.250000)
--> Applying Step 3/3: L3: X C[0] T[2]
New State Vector:
  |000⟩ : 0.5000 (P = 0.250000)
  |011⟩ : 0.5000 (P = 0.250000)
  |101⟩ : 0.5000 (P = 0.250000)
  |110⟩ : 0.5000 (P = 0.250000)
Final State Vector:
  |000⟩ : 0.5000 (P = 0.250000)
  |011⟩ : 0.5000 (P = 0.250000)
  |101⟩ : 0.5000 (P = 0.250000)
  |110⟩ : 0.5000 (P = 0.250000)

cliq> exit
Exiting.
```

At the end, qubit 2 is 1 exactly for the inputs `01` and `10`: `|011⟩` and `|101⟩`.

---

## 13. A shaky computer: NOISE

Real quantum computers make small mistakes. CLIQ can pretend to make them too. Put `NOISE`
lines at the top of your file:

| Line | What can go wrong after each gate |
|---|---|
| `NOISE BITFLIP = p` | An accidental X (0 and 1 swap) with chance p. |
| `NOISE PHASEFLIP = p` | An accidental Z (the hidden sign flips) with chance p. |
| `NOISE DEP = p` | "Depolarizing": a random X, Y or Z with chance p. |
| `NOISE FID = F` | Gate fidelity F (between 0 and 1, like 0.995). A lower F means more random errors. |
| `NOISE DAMP = p` | "Amplitude damping": a 1 can leak down to 0, like a battery running out. |
| `NOISE MEAS_ERROR = p` | A **reading mistake**: a measurement reports the wrong answer with chance p. |

These are the basic kinds. Further down are noise that builds up with
[time](#noise-that-takes-time-t1-and-t2), on [two qubits at once](#two-qubits-at-once-noise-dep2), and a kind you
[write yourself](#a-noise-of-your-own-kraus).

`p` is a chance from 0 to 1: `0.1` means 10%, and `1e-3` or `1/1000` work too. Anything else
(`2`, `-0.5`, `50%`, a word) is an error:

```text
Error: NOISE BITFLIP on line 1 is '2', but it must be a number from 0 to 1
```

The errors come right after a gate, and they
can hit **every qubit of the gate**: first its targets, then its controls, each with its own
chance. So a controlled NOT, which has two qubits, goes wrong more often than an `H`. When CLIQ
starts, it prints each noise setting. The long
decimals (like `0.10000000149011612`) are just how the computer stores 0.1; they are not a
mistake.

```cliq
# Each gate has a 10% chance of an extra accidental NOT
NOISE BITFLIP = 0.1
H [0]
X [0] [1]
```

```text
$ cliq 16-noise.cliq
Bit flip probability set to: 0.10000000149011612

cliq> run
Running from step 1 to end...
--> Applying Step 1/2: L3: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/2: L4: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)
Final State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> run 1000
Shots: 1000
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  00         422      0.422000
  11         410      0.410000
  01          90      0.090000
  10          78      0.078000

cliq> exit
Exiting.
```

In the step-by-step `run`, the fixed pattern of accidents (see below) happened to contain none,
so the state looks perfect. The 1000-shot experiment tells the real story. Without noise a Bell
pair only gives `00` and `11`. With 10% bit flips, the "impossible" answers
`01` and `10` now show up about one time in six.

Some things to know:

* When you step with `f`, `run` or `frun`, the noise follows a fixed pattern, so you get the
  same accidents every time. When an accident happens you see a line like
  `[bit-flip] Applied X on qubit [0] (p=0.5)`.
* `run <shots>` on a noisy circuit is also repeatable: the same file gives the same table every
  time.
* Set `CLIQ_SEED` to get **other** accidents that you can still repeat. With `CLIQ_SEED=7` the
  prompt draws its noise as `--seed 7` does ([below](#the-same-seed-the-same-luck)): `run 1000`
  prints the counts of `--json --shots 1000 --seed 7`, and `frun` right after starting CLIQ
  ends in the state of `--json --seed 7`. Another seed gives other accidents and another table.
* With `NOISE DAMP`, a qubit that does **not** leak changes a little too. Not seeing a leak makes
  it more likely that the qubit was 0 all along. After `NOISE DAMP = 0.3` and `H [0]`, the step
  says so, and the chance of a 1 has dropped from 50% to 41%:
  `[decoherence] No decay on qubit [0], so |1> is less likely (p=0.30000001192092896)`.
* VQE mode takes noise too ([chapter 14](#146-noisy-vqe)).

### Reading mistakes: `NOISE MEAS_ERROR`

The other noise kinds disturb the qubits. `MEAS_ERROR` is different: the qubit is fine, but
the **reading** can be wrong, like a scale that sometimes shows the wrong weight. When you
`MEASURE`, the qubit settles on its true value as usual, and then, with chance p, CLIQ reports
the other value. `if` and `while` see the reported value, because that is all a real program
would know.

```cliq
# The qubit really is 1, but the reader gets it wrong 35% of the time
NOISE MEAS_ERROR = 0.35
X [0]
MEASURE [0]
MEASURE [0]
MEASURE [0]
```

```text
$ cliq 16b-readout-error.cliq
Measurement error set to: 0.3499999940395355

cliq> run
Running from step 1 to end...
--> Applying Step 1/4: L3: X C[] T[0]
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/4: L4: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)
--> Applying Step 3/4: L5: MEASURE T[0]
  Measured qubit [0] = 1
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)
--> Applying Step 4/4: L6: MEASURE T[0]
  [meas-error] Qubit [0] is 1 but was read as 0 (p=0.3499999940395355)
  Measured qubit [0] = 0
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> run 1000
Shots: 1000
Qubits: 1
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  1         681      0.681000
  0         319      0.319000

cliq> exit
Exiting.
```

The first two readings were right. The third was a mistake: the line `[meas-error] Qubit [0]
is 1 but was read as 0` tells you so, and the state vector still shows the true `|1⟩`. In the
1000-shot experiment, every shot's final reading can also be wrong, so about a third of the
shots (319 here) show `0` even though the qubit is always 1.

### Noise for one gate or one qubit

On real computers some gates and some qubits are worse than others. You can say so: write the
gate, the qubit, or both, between the kind of noise and the `=`.

| Line | Where the rate holds |
|---|---|
| `NOISE DEP = 0.01` | every gate, every qubit |
| `NOISE DEP CNOT = 0.02` | every `CNOT` |
| `NOISE DEP [0] = 0.03` | qubit 0 (also `[0,2]` or `[range(3)]`) |
| `NOISE DEP CNOT [1] = 0.05` | qubit 1, when a `CNOT` touches it |

This works for `DEP`, `FID`, `DAMP`, `PHASEFLIP` and `BITFLIP`. `MEAS_ERROR` takes a qubit only,
because reading is not a gate. The qubit numbers are the ones in your circuit.

A gate name means the gate with its controls: `CNOT` (or `CX`), `CZ`, `CCX` (or `TOFFOLI`),
`CSWAP`, and so on. `X` alone means the `X` with no control, so `NOISE BITFLIP X = 0.1` leaves a
`CNOT` alone. A rate reaches every qubit of its gate, controls included.

When two lines of the same kind fit, the more exact one **replaces** the other (they are not
added): gate and qubit beats qubit, qubit beats gate, and gate beats the line for everything.
Of two lines for the very same gate and qubit, the later one wins.

```cliq
# Only the two-qubit gate is noisy, and qubit 1 is read badly
NOISE BITFLIP CNOT = 0.1
NOISE MEAS_ERROR [1] = 0.05
H [0]
X [0] [1]
```

```text
$ cliq 16c-noise-narrow.cliq
Bit flip probability for CNOT set to: 0.10000000149011612
Measurement error on qubit [1] set to: 0.05000000074505806

cliq> draw
Circuit: 2 qubits, 2 steps (none applied yet, dotted)

       1    2
q0 ┄┄┄┤H├┄┄┄●┄┄┄┄
            │
q1 ┄┄┄┄┄┄┄┄┄⊕┄┄┄┄

Legend: ● control   ⊕ NOT target   ┄ not applied yet
Noise (the narrowest rate holds): bit flip 0.1 on CX, readout error 0.05 on qubit [1]

cliq> run 1000
Shots: 1000
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  11         411      0.411000
  00         408      0.408000
  01         104      0.104000
  10          77      0.077000

cliq> exit
Exiting.
```

The `H` is clean. Only the `CNOT` can flip a bit, and `draw` lists the narrower rates for you.
A misspelled gate stops the run, so you never get a circuit without the noise you asked for:

```text
Error: NOISE DEP on line 1 names no gate 'CNOTT': write a gate such as H, X, CNOT, CZ, SWAP, Rx or a MATRIX: name, or a qubit as [0]
```

A line that names a qubit or a gate your circuit does not have only gets a warning.

### Keeping noise in a file

Several rates can go in one block. Inside it you may leave out the word `NOISE`:

```cliq
NOISE {
    DEP = 0.001          # every gate
    DEP CNOT = 0.02      # the two-qubit gate is worse
    MEAS_ERROR [1] = 0.03
}
H [0]
X [0] [1]
```

The same lines can live in a file of their own, so that many circuits share one description of a
machine. A noise file holds only noise lines, `KRAUS:` lines and `#` comments. Here is
[`16d-device.noise`](examples/16d-device.noise):

```text
# noise rates for a made-up two-qubit device
DEP = 0.001              # every gate
NOISE {
    DEP CNOT = 0.02      # the two-qubit gate is worse
    MEAS_ERROR [1] = 0.03
}
```

A circuit reads it with `NOISE FROM`. The file name is in quotes, and it is looked for beside the
circuit file ([`16d-noise-file.cliq`](examples/16d-noise-file.cliq)). As with `CHIP file`, it must be
in that folder or below it (no full path, no `..`); a file from elsewhere you give with `--noise`:

```text
# A Bell pair with the noise rates of a file
NOISE FROM "16d-device.noise"
H [0]
X [0] [1]
```

```text
$ cliq 16d-noise-file.cliq
Noise file: 16d-device.noise
Noise depolarization set to: 0.0010000000474974513
Noise depolarization for CNOT set to: 0.019999999552965164
Measurement error on qubit [1] set to: 0.029999999329447746

cliq> run 1000
Shots: 1000
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  00         489      0.489000
  11         465      0.465000
  01          23      0.023000
  10          23      0.023000

cliq> exit
Exiting.
```

You can also leave the circuit as it is and name the file when you run it, with `--noise`:

```text
$ cliq 02-bell.cliq --noise 16d-device.noise --density --expect "Z0 Z1"
<Z0 Z1> = 0.947377778938
```

The `--noise` file is read after the circuit. So for the same gate and qubit it wins over the
circuit's line, but a more exact line in the circuit still wins over a less exact one in the file.

Two limits: a noise file cannot load another one, and the website's editor has no files, so
`NOISE FROM` does not work there. Write the lines into the circuit instead.

### Noise that takes time: T1 and T2

So far an accident happens when a gate is used. A real qubit also goes wrong just by **waiting**.
Two times say how fast:

* **T1**: how long a 1 lasts before it falls back to 0. After a time T1, only about 37 out of
  100 are still 1.
* **T2**: how long a superposition keeps its hidden sign, the one `Z` flips. It can be at most
  twice T1.

Write them with a unit: `ns` (billionths of a second), `us` (millionths) or `ms` (thousandths).
`NOISE T1 = 100us` is for every qubit, `NOISE T1 [0] = 100us` for one.

Gates take time too. CLIQ assumes 32 ns for a gate on one qubit, 68 ns for two qubits, 408 ns
for three or more, and 2.3 us for reading. That is much less than T1, so to see the effect, this
circuit makes `I` (the gate that does nothing) last as long as T1
([`16e-relaxation.cliq`](examples/16e-relaxation.cliq)):

```cliq
# A 1 that fades: I does nothing, so make it a 100us wait
NOISE T1 = 100us
NOISE TIME I = 100us
X [0]
I [0]
```

```text
$ cliq 16e-relaxation.cliq
T1 set to: 100us
Gate time I set to: 100us
Gate times: 1Q 32ns, 2Q 68ns, 3Q and more 408ns, readout 2.3us (1 more NOISE TIME for single gates or qubits)

cliq> run 1000
Shots: 1000
Qubits: 1
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  0         646      0.646000
  1         354      0.354000

cliq> exit
Exiting.
```

Without noise the answer is always 1. Here only about a third are left. T2 works the same way on
a superposition. `H`, a wait, `H` should always give 0, but with this noise it only does so about
68 times in 100:

```cliq
# The same wait, for a qubit in superposition
NOISE T2 = 100us
NOISE TIME I = 100us
H [0]
I [0]
H [0]
```

A qubit ages while its own gates run and while it waits for other qubits. Gates on different
qubits run at the same time, each as early as it can. At the end, every qubit waits until the
last one is done. CLIQ does not age a qubit during its own reading (that is what `MEAS_ERROR` is
for).

`NOISE TIME` changes how long things take: `NOISE TIME 1Q = 25ns` (also `2Q`, `3Q`), a gate
(`NOISE TIME H = 20ns`), a gate on certain qubits (`NOISE TIME CNOT [0,1] = 250ns`) or reading
(`NOISE TIME MEAS = 1us`).

### Waiting is not free: `NOISE IDLE`

If you do not want to think in seconds, count **layers** instead. A layer is one round of gates
that happen at the same time. `NOISE IDLE = p` gives a qubit a random `X`, `Y` or `Z` with chance
p for every layer it sits out.

```cliq
# Qubit 0 waits while qubit 1 works
NOISE IDLE = 0.1
X [0]
H [1]
H [1]
H [1]
H [1]
```

```text
$ cliq idle.cliq --density --expect Z0
<Z0> = -0.650962958486
```

Without noise `<Z0>` is -1 (the qubit is surely 1). Qubit 0 sits out three layers, so now it is
still 1 only about 83 times in 100. (`--density` gives the exact average, see below.) If you give
both `IDLE` and `T1` or `T2`, a waiting qubit gets both.

### Two qubits at once: `NOISE DEP2`

`DEP` hits each qubit of a gate on its own. `DEP2` is **one** accident on both qubits of a
two-qubit gate together. There are 15 ways to put nothing, `X`, `Y` or `Z` on two qubits with at
least one of them not nothing, and `NOISE DEP2 = p` picks one of the 15, each with chance p/15.

```cliq
# A CNOT that goes wrong on both qubits together
NOISE DEP2 CNOT = 0.15
H [0]
X [0] [1]
```

```text
$ cliq dep2.cliq --density --expect "Z0 Z1"
<Z0 Z1> = 0.839999993642
```

A perfect Bell pair gives 1. Here 8 of the 15 accidents make the two qubits disagree, each with
chance 0.01, and `1 - 2 × 8 × 0.01 = 0.84`.

`DEP2` takes a gate, not a qubit. One-qubit gates are not affected by `NOISE DEP2 = p`, and a
gate on three or more qubits is an error:

```text
Error: NOISE DEP2 is a two-qubit error, but the gate on line 2 acts on 3 qubit(s): give it to two-qubit gates only, as in 'NOISE DEP2 CNOT = p'
```

### Reading 0 and 1 wrong differently

On real chips a 1 is often misread more than a 0. Give `MEAS_ERROR` two numbers: first the
chance of reading a 0 as 1, then of reading a 1 as 0. It takes a qubit too
(`NOISE MEAS_ERROR [0] = 0.02 0.05`).

```cliq
# A 1 is read wrong more often than a 0
NOISE MEAS_ERROR = 0.02 0.10
X [1]
```

```text
$ cliq readout.cliq
Measurement error set to: 0.019999999552965164 0.10000000149011612

cliq> run 1000
Shots: 1000
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  01         907      0.907000
  00          75      0.075000
  11          16      0.016000
  10           2      0.002000

cliq> exit
Exiting.
```

The truth is always `01`. Qubit 1 (a 1) is read as 0 about one time in ten, and qubit 0 (a 0) is
read as 1 about one time in fifty.

### A noise of your own: `KRAUS`

You can describe a kind of noise that CLIQ does not have. It is a list of matrices (the grids of
numbers of [chapter 11](#11-make-your-own-gates-matrix)), one for each thing that can happen.
Physicists call such a list a **channel**, and the matrices its **Kraus operators**. Each is
written row by row: `[a b c d]` for one qubit, 16 numbers for two.

This one lets a 1 fall to 0 with chance 0.19. The first matrix is "nothing fell", the second is
"it fell" ([`16f-kraus.cliq`](examples/16f-kraus.cliq)):

```cliq
# My own damping: a 1 falls to 0 with chance 0.19
KRAUS: MYDECAY = [1 0 0 0.9] [0 0.4358898943540674 0 0]
NOISE CHANNEL MYDECAY X = 1
X [0]
```

```text
$ cliq 16f-kraus.cliq
Noise channel MYDECAY for X set to: 1.0

cliq> f
--> Applying Step 1/1: L4: X C[] T[0]
  [channel] MYDECAY: operator 1 on qubit [0]
New State Vector:
  |1⟩ : 1.000 (P = 1.000000)

cliq> run 1000
Shots: 1000
Qubits: 1
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  1         808      0.808000
  0         192      0.192000

cliq> exit
Exiting.
```

`KRAUS:` only defines the channel. `NOISE CHANNEL NAME = p` puts it on your gates, with chance p
each time. It can name a gate or a qubit like the other rates (a two-qubit channel takes a gate
only, as `DEP2` does). The chances of all the things that can happen must add up to 100%, and
CLIQ checks that:

```text
Error: KRAUS on line 1 is not a channel: the sum of K^dag K over its operators is off from the identity by 1.900e-1 (at most 1e-8)
```

All of these lines can go in a noise file or a `NOISE { ... }` block, except `KRAUS:`, which
may be in a noise file but not in a block.

### The same seed, the same luck

With `--seed N` a noisy run with `--json` or `--expect` gives the same result every time, and
another seed gives another history. Here `flip.cliq` is `NOISE BITFLIP = 0.3` and `X [0]`.
A value of -1 means the qubit ended as 1, and +1 means the accident flipped it back to 0:

```text
$ cliq flip.cliq --expect Z0 --seed 9
<Z0> = -1
$ cliq flip.cliq --expect Z0 --seed 10
<Z0> = 1
$ cliq flip.cliq --expect Z0 --seed 10 --legacy-seed
<Z0> = -1
```

CLIQ 2.6.0 and earlier gave nearly the same noise for all small seeds: this circuit never flipped
for seeds 1 to 10. That is fixed, so a seeded noisy state, probability, measurement or expectation
can differ from what an older version printed. `--legacy-seed` brings the old results back. Shot
counts, and circuits without noise, have not changed.

### Exact noise instead of luck: `--density`

By default noise is sampled: each run flips a coin for every noisy gate, so one run is one
possible history, and you need many shots to see the average. With `--density`, CLIQ instead
follows the whole *mixture* of histories at once (a density matrix), so the answer is the exact
average and does not depend on luck. The more shots you take with `run <shots>`, the closer their
table comes to it, for every kind of noise. It works with `--json` and `--expect`, up to 13 qubits.

```cliq
# A bit flip that happens 10% of the time
NOISE BITFLIP = 0.1
X [0]
```

```text
$ cliq flip.cliq --density --expect Z0
<Z0> = -0.79999999702
$ cliq flip.cliq --density --json --no-state
{
  "mode": "density",
  "qubits": 1,
  "purity": 0.8199999976158141,
  "marginals": [[0.10000000149011612, 0.8999999985098839]],
  ...
}
```

The qubit ends as 1 with probability 0.9, so `<Z0> = 0.1 - 0.9 = -0.8`. The `purity` is 1 for
a clean state and falls toward `1/2^n` as noise mixes it; without `--no-state` the JSON has the
whole `density_matrix` and `probabilities` in place of `statevector`. (Noise strengths are kept
in single precision, which is why 0.1 shows as 0.10000000149.)

Two things to know: `--density` cannot follow a measurement that later gates depend on, so
circuits with `if`/`while` on measured bits are refused (`MEASURE` itself is fine and removes
coherence). `--backend stabilizer|mps` take `NOISE` as sampled histories, not as a density matrix
([large circuits](#noise-on-large-circuits)).

### The noise of a real chip: `NOISE FROM ibm_fez`

CLIQ carries the calibration of six IBM chips (`ibm_fez`, `ibm_marrakesh`, `ibm_kingston`,
`ibm_pittsburgh`, `ibm_torino`, `ibm_brisbane`), so no account is needed:

```cliq
# A Bell pair with the errors of IBM's ibm_fez
NOISE FROM ibm_fez
H [0]
CNOT [0,1]
```

A quoted name (`NOISE FROM "device.noise"`) is a file; a name without quotes is a chip.
`--noise ibm_fez` does the same from the command line. The numbers are a **dated snapshot, not
today's machine**, and every run says which day they are from.

What is taken from the data, for each chip qubit and link the circuit uses:

* **Gates.** The circuit is placed on the chip (`CHIP` and `MAP` work as in chapter 19; without
  them CLIQ picks a layout that needs few SWAPs, not the one with the lowest errors, and prints
  it). A one-qubit gate costs as many `sx` or `x` pulses as the chip needs (`Z`, `S`, `T`, `Rz`
  are free), a two-qubit gate as many `cz` or `ecr` gates (`CNOT` 1, `SWAP` 3, `RZZ` 2), `CCX` and
  `CCZ` 6, `CSWAP` 8. How the pulses around them are counted is a simplification of what a
  compiler would write. Gates on three or more qubits other than these are refused.
* **Time.** IBM's reported gate error already includes relaxation, so CLIQ adds only the
  depolarizing error that `T1` and `T2` do not explain (as Qiskit Aer's `from_backend`), and lets
  qubits relax for gate and waiting times. `T2` above `2*T1` is cut to `2*T1`, and CLIQ says for
  how many qubits.
* **Readout.** The two chances (0 read as 1, 1 read as 0) are kept apart.
* **Broken links** (error 0.5 or more) and unmeasured qubits are routed around.

Your own `NOISE` lines add to the chip's errors; a `MEAS_ERROR` line replaces the chip's readout
for its qubit. `T1`, `T2` and `TIME` lines are refused, as the chip has its own. One circuit
takes one chip, and a `CHIP` line, if there is one, must name it.

With an IBM account, `cliq devices ibm:ibm_fez` also saves today's calibration on your computer
(under the CLIQ settings folder, in `noise/`), and `NOISE FROM ibm_fez` uses that copy from then
on ("your saved copy"). With `--json` the saving is said on stderr. Delete the file to go back to the built-in one. The built-in numbers come
from qiskit-ibm-runtime (Apache 2.0); `cliq noise --license` prints the licence.

### What the noise does: `cliq noise`

`cliq noise FILE` puts the ideal and the noisy chances side by side and says which noise hurts
most. It works for any `NOISE` lines, not only a chip's:

```text
$ cliq noise bell-fez.cliq
Noise report: 2 qubit(s), qubit 0 leftmost, exact, by the density matrix
  noise of ibm_fez: data of 2025-02-26 (a snapshot, not today's machine)
  layout on ibm_fez, chosen to need few SWAPs and not by error rates: MAP 0->0, 1->1
  7 of the 176 links of ibm_fez are broken or not measured and are routed around

  result   ideal    noisy
  00      0.5000   0.4921
  11      0.5000   0.4776
  01      0.0000   0.0155
  10      0.0000   0.0147

Total variation distance  0.0302
Hellinger fidelity        0.9697
State fidelity            0.9874  (before the readout)

What hurts most (fidelity gained with it off):
  readout errors of ibm_fez       +0.0225   state +0.0000
  gate errors of ibm_fez          +0.0059   state +0.0097
  relaxation of ibm_fez (T1, T2)  +0.0015   state +0.0028
The gains need not add up to what all the noise costs: errors overlap.
```

* **Total variation distance** is half the sum of the differences between the two columns: 0
  means the same.
* **Hellinger fidelity** is `(sum of sqrt(ideal * noisy))^2`, as Qiskit's `hellinger_fidelity`: 1
  means the same.
* **State fidelity** compares the quantum states before the readout, so it also sees errors that
  do not change the chances. It is shown for exact runs of circuits without measurements.
* **What hurts most** reruns the circuit with one source of noise off and says how much the
  Hellinger fidelity rises, largest first. Errors overlap, so the gains need not add up.

Up to 13 qubits without `if`/`while` the numbers are exact. Above that, or with `--shots N`, they
are counted over shots, with `+-` standard errors; `--seed` repeats them. Noisy shots of large
circuits are slow, since each one runs the whole circuit once for every source of noise. So unless
you say `--shots`, there are 2000 up to 14 qubits and half as many for each qubit above that, not
below 100 (18 qubits: 125), and `cliq` says on stderr how long a slow report will still take.
`--json` prints the same report for programs, `noise` at the `cliq>` prompt prints it for the
loaded circuit, and in Python it is `cliq.noise_report` (`ideal` and `noisy` list at most the 4096
likeliest outcomes; `outcomes_total` says how many there are). The playground has a Noise tab, for
circuits of up to 14 qubits.

### Noise on large circuits

The state vector stops at 24 qubits. The two backends of [17.5](#175-big-circuits---backend-stabilizer-and---backend-mps)
take noisy circuits too: each run, and each shot, follows **one noisy history**, drawn at
random. Here `ghz60.cliq` is `NOISE DEP = 0.002`, `H [0]` and 59 `CNOT`s in a row:

```bash
cliq ghz60.cliq --backend stabilizer --json --shots 1000 --seed 1 --no-state
```

A perfect GHZ state only gives all zeros or all ones. Here 838 of the 1000 shots do, and the
rest are spread over 126 other bitstrings.

* **MPS** takes every kind of noise, `DAMP`, `T1` and your own `KRAUS:` channels included.
* **Stabilizer** takes what a Clifford simulator can hold: the Pauli errors (`DEP`, `FID`,
  `PHASEFLIP`, `BITFLIP`, `DEP2`, `IDLE`, readout errors, `SWAP` and `LINK`, a chip's gate
  errors), and relaxation where `T2` is not longer than `T1`, which is exactly a mixture of resets
  and `Z` errors. It refuses `DAMP` and `CHANNEL` lines and says why.
* With a longer `T2` (only `T1` typed means `T2 = 2 T1`, and many chip qubits are like this),
  add `--approximate`. The relaxation is then applied as `X`, `Y` and `Z` errors. That keeps how
  fast coherence fades, but not that a relaxing qubit drifts to 0, so the output says
  `approximate`.

The marginals, `--expect` values and stabilizers are those of **one** noisy history, as the state
of the default simulator is; for averages use `--shots` and count. Shots of a large noisy circuit
each run the whole circuit, and `cliq` says on stderr how long a slow run will take.

### Taking noise back out: `--mitigate`

Real machines cannot switch noise off, but a value such as `<Z0 Z1>` can be corrected
afterwards. CLIQ does this two ways:

* `readout`: if you know how often a 0 is read as 1 and a 1 as 0, the wrong readings can be
  undone on average (each qubit's 2x2 confusion matrix is inverted).
* `zne`, **zero-noise extrapolation**: run every gate `G` once, then as `G G^-1 G` (3 times the
  noise), then 5 times. Draw the line (a curve, really) through the three results and read it
  where the noise would be 0: `(15 v1 - 10 v3 + 3 v5) / 8`.

`bell.cliq` is a noisy Bell pair:

```cliq
# A noisy Bell pair
NOISE DEP = 0.05
NOISE MEAS_ERROR = 0.04
H [0]
CNOT [0,1]
```

```text
$ cliq bell.cliq --expect "Z0 Z1" --mitigate readout,zne --seed 1
<Z0 Z1> with noise, 4096 shots per term (seed 1)
  ideal        1.000000
  raw          0.740234 +- 0.010505
  mitigated    0.971486 +- 0.030297   (readout inversion and zero-noise extrapolation at 1, 3, 5)
  noise run  1x 0.874568, 3x 0.710154, 5x 0.584968
```

* **ideal** is the value without noise, **raw** what the noisy machine measures.
* The `+-` is the **shot error**: each Pauli term is measured `--shots` times (4096 unless you
  say). Mitigation makes it larger. That is its price.
* **noise run** is the value at 1, 3 and 5 times the noise, already corrected for readout when
  you ask for `readout`.
* Neither way is exact. `zne` assumes the value changes smoothly with the noise; a value that
  leaves [-1, 1] is cut back and named. Such a value is the edge of the range, not a measurement.
* When every shot agrees, the `+-` is not 0: CLIQ allows for one outcome in `shots + 2` that did
  not happen.
* A qubit that is read almost like a coin toss (`NOISE MEAS_ERROR = 0.48`) cannot really be
  corrected: CLIQ inverts it, multiplies the shot noise, and warns you.

It needs `NOISE` lines and at most 13 qubits (the chances come from the density matrix), and
cannot follow `if` or `while`. The change of basis before a measurement is taken to be noiseless.
With `--json` the same numbers are under `"mitigation"`. At the `cliq>` prompt type
`mitigate readout,zne Z0 Z1`; in Python use `cliq.mitigate`; the playground has a **Mitigate**
tab (up to 9 qubits), and VS Code has **Error mitigation** under `CLIQ: Run with Backend...`.
[VQE](#146-noisy-vqe) can mitigate its energy too.

---

## 14. Finding the lowest energy: VQE mode

### 14.1 The idea

**VQE** stands for *Variational Quantum Eigensolver*. That is a fancy name for a simple game:

1. Scientists describe a tiny physics system (like a molecule) by its **energy rule**, called
   a **Hamiltonian**. Nature always likes the lowest energy, so finding the lowest possible
   energy (the *ground energy*) tells you a lot about the system.
2. You write a circuit with **knobs**: angles marked with `@`. This circuit is called the
   *ansatz* (a German word for "first guess").
3. CLIQ turns the knobs again and again, keeping the changes that lower the energy, until it
   cannot go any lower. That is the answer.

### 14.2 A first VQE

```cliq
# One knob (@): turn qubit 0 by an angle the computer will choose
Ry(@) [0]
```

Run it with `--vqe`. CLIQ asks four questions:

1. **Hamiltonian**: the energy rule (see below).
2. **Number of iterations**: how many tries CLIQ may make for each starting guess (1 to 10000).
3. **Number of shots**: how many pretend measurements to use for an extra "real hardware"
   style estimate (1 to 100000).
4. **Output JSON file**: a file name where CLIQ saves all the results.

```text
$ cliq 21-vqe-one-qubit.cliq --vqe
=== VQE Mode ===
Circuit Analysis:
  Number of qubits: 1
  Number of parameters (@): 1
  Measurements found: ✓ No

Enter Hamiltonian (e.g., "Z0 Z1 + 0.5*X0 X1"):
> Z0
Number of iterations:
> 100
Number of shots:
> 1000
Output JSON file:
> vqe1.json

🚀 Starting VQE optimization...

=== VQE Final Results ===
Optimized Energy: -1.00000000
Analytical Energy: -1.00000000
Absolute Error: 0.00e+00
Relative Error: 0.000000%
Shot Estimate (1000 shots): -1.000000 ± 0.000000
Iterations: 47
Execution Time: 0 ms
Results saved to: vqe1.json
========================
```

The energy rule `Z0` means "energy is +1 if qubit 0 is 0, and −1 if it is 1". The lowest
energy is −1, and CLIQ found it: it turned the knob to about 3.14 (that is π, half a turn),
which turns 0 into 1.

What the results mean:

* **Optimized Energy**: the lowest energy CLIQ reached by turning the knobs.
* **Analytical Energy**: the true lowest energy, worked out exactly (for up to 16 qubits). If
  the two match, the circuit was good enough. If the optimized energy stays higher, your
  circuit cannot reach the lowest state: add more knobs or more gates.
* **Absolute / Relative Error**: how far apart those two are.
* **Shot Estimate**: the energy you would measure on a real machine with that many shots, with
  its uncertainty (the number after `±`).
* **Iterations**: how many improvement steps were used.

### 14.3 Writing a Hamiltonian

A Hamiltonian is a sum of **terms**. Each term is an optional number times some **Pauli
letters**, each followed by a qubit number:

* `X3` means "X on qubit 3"; `Y0`, `Z1` are the same idea. `I` means "nothing".
* Letters next to each other are multiplied: `Z0 Z1` (or `Z0*Z1`).
* A number in front scales a term: `0.5*X0 X1`, `-2 Z0`, `1e-3 Z2`.
* Join terms with `+` or `-`: `Z0 Z1 + 0.5*X0 X1`.

For example, with the same one-knob circuit and the rule `Z0 + 0.5*X0`:

```text
$ cliq 21-vqe-one-qubit.cliq --vqe
=== VQE Mode ===
Circuit Analysis:
  Number of qubits: 1
  Number of parameters (@): 1
  Measurements found: ✓ No

Enter Hamiltonian (e.g., "Z0 Z1 + 0.5*X0 X1"):
> Z0 + 0.5*X0
Number of iterations:
> 100
Number of shots:
> 1000
Output JSON file:
> vqe3.json

🚀 Starting VQE optimization...

=== VQE Final Results ===
Optimized Energy: -1.11803399
Analytical Energy: -1.11803399
Absolute Error: 2.22e-16
Relative Error: 0.000000%
Shot Estimate (1000 shots): -1.127000 ± 0.020000
Iterations: 48
Execution Time: 0 ms
Results saved to: vqe3.json
========================
```

This time the answer is not a whole number (−1.118...), and the shot estimate has a small
uncertainty, just like a real experiment.

### 14.4 The results file

CLIQ writes everything to the JSON file you named (JSON is a common text format for data). This
is the file from the first run:

```text
$ cat vqe1.json
{
  "hamiltonian": "Z0",
  "circuit": "# One knob (@): turn qubit 0 by an angle the computer will choose\nRy(@) [0]\n",
  "num_qubits": 1,
  "num_parameters": 1,
  "max_iterations": 100,
  "iterations_used": 47,
  "shots": 1000,
  "seed": 42,
  "starts": 8,
  "optimized_energy": -1,
  "analytical_energy": -1,
  "absolute_error": 0,
  "shot_estimate": -1,
  "shot_standard_error": 0,
  "optimized_parameters": [3.1415926536485146],
  "energy_history": [-0.05297462121725327, -0.8682158909612961, -0.8929109243149835, -0.9999977013687897, -0.9999999968324639, -1],
  "final_circuit": "Ry(3.141593) [] [0]",
  "execution_time_ms": 0
}
```

`seed` and `starts` say how the 8 random starting guesses were drawn (set `CLIQ_SEED` to
try other ones), `optimized_parameters` are the best knob values (in radians), `energy_history` shows how the
energy went down, and `final_circuit` is your circuit with the knobs filled in.

### 14.5 Rules for VQE circuits

* Only `Rx`, `Ry`, `Rz`, `Ph` and `RPh` can have a knob.
* Each gate has at most **one** `@`, but it can be inside maths: `Ry(2*@+0.5)`, `Rz(@/2)`,
  `Rx(pi*@)`, `Ry(-@)`.
* Each `@` gate is its own knob. A loop or macro that makes 3 `@` gates makes 3 knobs.
  `Ry(@) [0,1]` is one knob shared by both targets.
* No `MEASURE` and no `if`/`while` blocks in a VQE circuit (the energy is measured
  on the final state). `DEFINE`, `for`, `MACRO` and `WITH` are fine, and so is `NOISE`
  ([14.6](#146-noisy-vqe)).
* At most 24 qubits (circuit and Hamiltonian together). Above 16 qubits the exact answer is not
  worked out, and above about 20 each iteration takes seconds to minutes (see `docs/VQE_AUDIT.md`).

What happens if you forget the rules:

```text
$ cliq 01-coin.cliq --vqe
Error: --vqe flag is used but no parameterized gates ('@') were found in the circuit.
VQE mode requires at least one parameterized gate (e.g., Rx(@)).
```

```text
$ cliq errors/at-without-vqe.cliq
Error: Circuit contains parameterized gates ('@') but --vqe flag is not used.
Please run with '--vqe' to enable Variational Quantum Eigensolver mode.
```

(`errors/at-without-vqe.cliq` holds `Ry(@) [0]`. A circuit with knobs needs `--vqe`.)

Bad answers to the questions get a warning. CLIQ checks the answers after all four questions,
and then stops without running the search. Like every VQE run that ends without a result (a
Hamiltonian it cannot read, input that ends before the last question, a results file it cannot
save), it finishes with exit code 1, so a script can tell it apart from a run that worked:

```text
$ cliq 21-vqe-one-qubit.cliq --vqe
=== VQE Mode ===
Circuit Analysis:
  Number of qubits: 1
  Number of parameters (@): 1
  Measurements found: ✓ No

Enter Hamiltonian (e.g., "Z0 Z1 + 0.5*X0 X1"):
> Z0
Number of iterations:
> lots
Number of shots:
> 100
Output JSON file:
> x.json
⚠️  Invalid iterations. Please enter a valid integer.
(exit code 1)
```

### 14.6 Noisy VQE

Add `NOISE` lines to the circuit (or `--noise FILE`) and VQE answers a second question: how low
does the energy get **on a noisy machine**? `CLIQ` first finds the best angles without noise, then
goes on from there on the noisy energy, taken exactly from the density matrix (so at most 13
qubits). Here `h.cliq` is:

```cliq-vqe
NOISE DEP = 0.02
NOISE MEAS_ERROR = 0.02
Ry(@) [0]
CNOT [0,1]
Ry(@) [1]
```

```bash
cliq h.cliq --vqe --mitigate readout,zne
```

With the Hamiltonian `Z0 Z1 + 0.5*X0 X1 - 0.3*Z0`, 200 iterations and 4000 shots the results are:

```text
Noisy Energy: -1.45330628
Ideal Energy (same angles): -1.58292522
Noise Gap: 0.12961894
Best Energy without noise: -1.58309519
Analytical Energy: -1.58309519
Absolute Error: 1.30e-01
Relative Error: 8.198427%
Shot Estimate (4000 shots): -1.348350 ± 0.010758
Mitigated Energy: -1.556185 ± 0.028825
Clipped to [-1, 1]: Z0 Z1
```

* **Noisy Energy** is the lowest the search found with noise. **Ideal Energy (same angles)** is what
  those angles would give on a perfect machine, and the **Noise Gap** is the difference. Both
  describe the state, so the **Noisy Energy** leaves readout errors (`MEAS_ERROR`) out.
* The **Shot Estimate** now includes the readout errors, as a machine would measure it.
* **Mitigated Energy** appears with `--mitigate` ([chapter 13](#taking-noise-back-out---mitigate)).
* The results file gains `ideal_energy`, `noise_gap`, `ideal_optimum` and, with mitigation,
  `mitigated_energy` and `mitigated_error`. `final_circuit` holds the gates with their angles,
  without your `NOISE` lines.

In Python: `cliq.vqe(ansatz, ham, noise="device.noise", mitigate="zne")`.
`r.measured_energy` and `r.measured_error` are the Shot Estimate (give `shots=`, or `mitigate=`).
On the command line `--vqe` asks for the number of shots itself, and refuses `--shots`.

### 14.7 Other optimisers and starting points

By default CLIQ uses BFGS from 8 random starts. Two more options go on the command line next to
`--vqe`:

```text
$ cliq 21-vqe-one-qubit.cliq --vqe --optimizer cobyla
```

* `--optimizer bfgs` (the default), `lbfgs` (the same idea with less memory, for many knobs),
  `cobyla` (needs no gradient; "iterations" then counts energy evaluations) or `spsa` (a noisy
  random-direction method; it gets close, not exact).
* `--init zero` makes the first start all zeros instead of random. For a chemistry circuit that
  is the Hartree-Fock state, the natural place to begin.

The results file then also says which `optimizer` and `initial_point` were used. The same
`CLIQ_SEED` always gives the same answer, with any number of threads.

### 14.8 Sharing a knob between gates

Give the `@` a name and every gate with that name turns together:

```cliq
Ry(@a) [0]
Ry(@b) [1]
Rx(2*@a) [1]
```

Here there are two knobs, `a` and `b`. A plain `@` is still its own knob.

### 14.9 Ready-made circuits: UCCSD and QAOA

```text
$ cliq ansatz uccsd --electrons 2 --qubits 4 > h2.cliq
$ cliq ansatz qaoa --maxcut 0-1,1-2,0-2 --layers 2 > cut.cliq
$ cliq hamiltonian --maxcut 0-1,1-2,0-2
0.5*Z0 Z1 + 0.5*Z1 Z2 + 0.5*Z0 Z2 - 1.5*I
```

* `ansatz uccsd` writes the unitary coupled-cluster circuit for a molecule with that many
  electrons in that many spin orbitals (Jordan-Wigner, spin orbitals `2p` up and `2p+1` down, as
  OpenFermion numbers them): the Hartree-Fock state, then one knob per single or double
  excitation. Run it with `--init zero`.
* `ansatz qaoa` writes a QAOA circuit with the given number of layers (default 1) for MaxCut on
  a graph (`0-1,1-2:2.5` for weighted edges) or for any Hamiltonian of `Z` terms
  (`--ising 'Z0 Z1 + 0.5*Z2'`). `hamiltonian --maxcut` gives the matching energy; its lowest
  value is minus the biggest cut.

### 14.10 Hamiltonians from OpenFermion

At the Hamiltonian question you can write `@file` instead of the formula. The file can hold a
Hamiltonian written as in 14.3 or OpenFermion's own text (what `print(qubit_operator)` shows,
for example `(0.17+0j) [Z0] +`). `cliq hamiltonian --openfermion file` prints the converted
formula without running anything. H2 with the UCCSD circuit above:

```text
$ cliq h2.cliq --vqe --init zero --optimizer lbfgs
> @h2.of
> 200
> 1000
> out.json
Optimized Energy: -1.13728383
Analytical Energy: -1.13728383
```

---

## 15. When things go wrong: errors and warnings

CLIQ checks your whole file **before** it starts. There are two kinds of problems:

* An **error** stops CLIQ right away. It prints the problem and the line number, and finishes
  with exit code 1. Fix the line and try again.
* A **warning** (`Warning: Unrecognized syntax on line N`) means CLIQ did not understand a
  line, so it **skipped that line** and carried on. Always read warnings: a skipped line is
  usually a typo.

Here are the most common mistakes. Each file is in `docs/examples/errors/`.

**A gate that does not exist** (`FOO [1]`):

```text
$ cliq errors/unknown-gate.cliq
Error: Unknown gate 'FOO' on line 2
  Gates: H X Y Z S T SWAP, Rx/Ry/Rz/Ph/Rph(angle), P U U2 U3 SX SDG TDG ISWAP RXX RYY RZZ, CX CZ CH CCX CCZ CSWAP CRx/CRy/CRz(angle), or a MATRIX: definition
(exit code 1)
```

**Two lists on a gate that takes one** (`CX [0] [1]`): names such as `CX`, `CCX` and `CSWAP` take all
their qubits in one list, controls first. The message shows both ways to write your line:

```text
Error: Unknown gate 'CX' on line 1
  CX takes one list, controls first: CX [0,1]. With two lists it is X [0] [1]
```

**Lower-case gate names** (`h [0]`):

```text
$ cliq errors/lowercase.cliq
Error: Unknown gate 'h' on line 1
  Gates: H X Y Z S T SWAP, Rx/Ry/Rz/Ph/Rph(angle), P U U2 U3 SX SDG TDG ISWAP RXX RYY RZZ, CX CZ CH CCX CCZ CSWAP CRx/CRy/CRz(angle), or a MATRIX: definition
```

**Using a qubit twice in one gate** (`X [0] [0]`, a qubit cannot control itself):

```text
$ cliq errors/same-qubit.cliq
Error: Gate on line 1 uses qubit 0 more than once
```

**SWAP with the wrong number of qubits** (`SWAP [0]`):

```text
$ cliq errors/swap-one.cliq
Error: SWAP on line 1 needs exactly two targets
```

**A name where a qubit number should be** (`H [a]`, with no DEFINE for `a`):

```text
$ cliq errors/name-as-qubit.cliq
Error: Invalid qubit 'a' on line 1
```

**A block without its end** (a `for` with no `endfor`):

```text
$ cliq errors/missing-end.cliq
An error occurred: For loop starting at line 1 is missing 'end' statement
```

**The old measurement style** (`! [0]`):

```text
$ cliq errors/old-measure.cliq
An error occurred: Invalid measurement syntax '! [0]' on line 1. Use 'MEASURE [0]' instead.
(exit code 1)
```

**Too many qubits to simulate** (`H [30]`). Opened on its own the file gives the prompt without a
state (chapter 6); asking for results is the error:

```text
$ cliq errors/too-many-qubits.cliq --json
Error: The circuit uses 31 qubits; at most 24 are supported
```

**A matrix with the wrong number of targets** (a 4 × 4 matrix on one qubit):

```text
$ cliq errors/matrix-size.cliq
Error: Matrix 'Big' is 4x4 and acts on 2 qubit(s), but line 2 gives it 1 target(s)
```

**A file CLIQ does not understand at all** (`H 0` and `CNOT 0 1` are not CLIQ syntax; it
should be `H [0]` and `X [0] [1]`). These are warnings, so CLIQ starts with an empty circuit:

```text
$ cliq errors/unrecognized.cliq
Warning: Unrecognized syntax on line 1: H 0
Warning: Unrecognized syntax on line 2: CNOT 0 1

cliq> state
Current step: 1/0
At end of circuit.
State Vector:
  |0⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

**A file that does not exist:**

```text
$ cliq nothere.cliq
Error: File not found: /home/you/CLIQ/docs/examples/nothere.cliq
```

> All six sample files in `release/` work. Note that `test_while_measure.cliq` spins its
> `while` loop the full 10,000 rounds, because nothing in the loop ever changes qubit 0.

---

## 16. Big projects: complete examples

These examples combine many features. Each one is a file in `docs/examples/`, and each output
below is a real run with `CLIQ_SEED=42`.

### 16.1 Project: quantum teleportation

**The story.** Alice has a qubit with a secret mix in it: 75% chance of 0 and 25% chance of 1.
She wants to send that exact mix to Bob. But a mix cannot be copied, and if she measures it,
the mix is destroyed. Quantum teleportation solves this: using one entangled pair and two
ordinary bits of information, Bob's qubit ends up with Alice's mix.

Features used: `DEFINE`, a rotation, entanglement, `MEASURE` and `if`.

```cliq
# Quantum teleportation: move the state of qubit 0 onto qubit 2
DEFINE ALICE = 0
DEFINE LINK = 1
DEFINE BOB = 2

# 1. Make a "message" state on Alice's qubit: 75% chance of 0, 25% chance of 1
Ry(pi/3) [ALICE]

# 2. Make an entangled pair shared by Alice (LINK) and Bob
H [LINK]
X [LINK] [BOB]

# 3. Alice mixes her message into the pair and measures both her qubits
X [ALICE] [LINK]
H [ALICE]
MEASURE [ALICE, LINK]

# 4. Bob fixes his qubit using Alice's two results
if [1] == 1:
    X [BOB]
endif
if [0] == 1:
    Z [BOB]
endif
```

```text
$ cliq 23-teleport.cliq
Defined: ALICE = 0
Defined: LINK = 1
Defined: BOB = 2

cliq> run
Running from step 1 to end...
--> Applying Step 1/8: L7: Ry(pi/3) C[] T[0]
New State Vector:
  |000⟩ : 0.8660 (P = 0.750000)
  |100⟩ : 0.5000 (P = 0.250000)
--> Applying Step 2/8: L10: H C[] T[1]
New State Vector:
  |000⟩ : 0.6124 (P = 0.375000)
  |010⟩ : 0.6124 (P = 0.375000)
  |100⟩ : 0.3536 (P = 0.125000)
  |110⟩ : 0.3536 (P = 0.125000)
--> Applying Step 3/8: L11: X C[1] T[2]
New State Vector:
  |000⟩ : 0.6124 (P = 0.375000)
  |011⟩ : 0.6124 (P = 0.375000)
  |100⟩ : 0.3536 (P = 0.125000)
  |111⟩ : 0.3536 (P = 0.125000)
--> Applying Step 4/8: L14: X C[0] T[1]
New State Vector:
  |000⟩ : 0.6124 (P = 0.375000)
  |011⟩ : 0.6124 (P = 0.375000)
  |101⟩ : 0.3536 (P = 0.125000)
  |110⟩ : 0.3536 (P = 0.125000)
--> Applying Step 5/8: L15: H C[] T[0]
New State Vector:
  |000⟩ : 0.4330 (P = 0.187500)
  |001⟩ : 0.2500 (P = 0.062500)
  |010⟩ : 0.2500 (P = 0.062500)
  |011⟩ : 0.4330 (P = 0.187500)
  |100⟩ : 0.4330 (P = 0.187500)
  |101⟩ : -0.2500 (P = 0.062500)
  |110⟩ : -0.2500 (P = 0.062500)
  |111⟩ : 0.4330 (P = 0.187500)
--> Applying Step 6/8: L16: MEASURE T[0, 1]
  Measured qubit [0] = 1
  Measured qubit [1] = 0
New State Vector:
  |100⟩ : 0.8660 (P = 0.750000)
  |101⟩ : -0.5000 (P = 0.250000)
--> Applying Step 7/8: L19: IF [1] == 1 (1 operations)
Condition not met for L19: IF [1] == 1 (1 operations)
New State Vector:
  |100⟩ : 0.8660 (P = 0.750000)
  |101⟩ : -0.5000 (P = 0.250000)
--> Applying Step 8/8: L22: IF [0] == 1 (1 operations)
Condition met for L22: IF [0] == 1 (1 operations)
  [if] Executing 1 operation(s) inside conditional...
    [if] -> L23: Z C[] T[2]
New State Vector:
  |100⟩ : 0.8660 (P = 0.750000)
  |101⟩ : 0.5000 (P = 0.250000)
Final State Vector:
  |100⟩ : 0.8660 (P = 0.750000)
  |101⟩ : 0.5000 (P = 0.250000)

cliq> show 2
|0> 0.750000
|1> 0.250000

cliq> draw
Circuit: 3 qubits, 8 steps (all applied)

           1       2    3    4    5    6   7 if [1] == 1 end 8 if [0] == 1 end
q0 ───┤Ry(pi/3)├─────────────●───┤H├──┤M├──┆─────────────┆───┆─────────────┆───
                             │             ┆             ┆   ┆             ┆
q1 ───────────────┤H├───●────⊕────────┤M├──┆─────────────┆───┆─────────────┆───
                        │                  ┆             ┆   ┆             ┆
q2 ─────────────────────⊕──────────────────┆────────┤X├──┆───┆────────┤Z├──┆───

Legend: ● control   ⊕ NOT target   ┤M├ measure   ┆ if/while block

cliq> exit
Exiting.
```

`show 2` proves it: Bob's qubit 2 has exactly 75% / 25%, the same mix Alice started with. Try
other angles in step 1 (`pi/2`, `pi/5`, ...) and other seeds: whatever Alice measures, Bob's
qubit always ends up with her mix.

### 16.2 Project: Grover's search, find the secret in one try

**The story.** A box hides a secret number from 0 to 3. A normal computer has to try numbers
one by one, needing up to 3 guesses. A quantum computer running **Grover's algorithm** asks the
oracle once, about all numbers at the same time, and then uses a trick called *diffusion* to
make the right answer stand out.

Features used: `DEFINE`, `ORACLE`, lists of targets, controlled gates, `run <shots>` and
`show`.

```cliq
# Grover search: find the secret 2-bit number (here 3 = binary 11) in ONE try
DEFINE SECRET = 3

# Helper qubit 2 is put in the "minus" state so the oracle flips a sign
X [2]
H [2]

# Start with every answer equally likely
H [0,1]

# Ask the oracle: it marks the secret answer
ORACLE [0,1] [2] [SECRET]

# Diffusion: turn the sign mark into a big probability
H [0,1]
X [0,1]
H [1]
X [0] [1]
H [1]
X [0,1]
H [0,1]
```

```text
$ cliq 24-grover.cliq
Defined: SECRET = 3

cliq> run
Running from step 1 to end...
--> Applying Step 1/11: L5: X C[] T[2]
New State Vector:
  |001⟩ : 1.000 (P = 1.000000)
--> Applying Step 2/11: L6: H C[] T[2]
New State Vector:
  |000⟩ : 0.7071 (P = 0.500000)
  |001⟩ : -0.7071 (P = 0.500000)
--> Applying Step 3/11: L9: H C[] T[0,1]
New State Vector:
  |000⟩ : 0.3536 (P = 0.125000)
  |001⟩ : -0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : 0.3536 (P = 0.125000)
  |101⟩ : -0.3536 (P = 0.125000)
  |110⟩ : 0.3536 (P = 0.125000)
  |111⟩ : -0.3536 (P = 0.125000)
--> Applying Step 4/11: L12: X C[0,1] T[2]
New State Vector:
  |000⟩ : 0.3536 (P = 0.125000)
  |001⟩ : -0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : 0.3536 (P = 0.125000)
  |101⟩ : -0.3536 (P = 0.125000)
  |110⟩ : -0.3536 (P = 0.125000)
  |111⟩ : 0.3536 (P = 0.125000)
--> Applying Step 5/11: L15: H C[] T[0,1]
New State Vector:
  |000⟩ : 0.3536 (P = 0.125000)
  |001⟩ : -0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : 0.3536 (P = 0.125000)
  |101⟩ : -0.3536 (P = 0.125000)
  |110⟩ : -0.3536 (P = 0.125000)
  |111⟩ : 0.3536 (P = 0.125000)
--> Applying Step 6/11: L16: X C[] T[0,1]
New State Vector:
  |000⟩ : -0.3536 (P = 0.125000)
  |001⟩ : 0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : 0.3536 (P = 0.125000)
  |101⟩ : -0.3536 (P = 0.125000)
  |110⟩ : 0.3536 (P = 0.125000)
  |111⟩ : -0.3536 (P = 0.125000)
--> Applying Step 7/11: L17: H C[] T[1]
New State Vector:
  |010⟩ : -0.5000 (P = 0.250000)
  |011⟩ : 0.5000 (P = 0.250000)
  |100⟩ : 0.5000 (P = 0.250000)
  |101⟩ : -0.5000 (P = 0.250000)
--> Applying Step 8/11: L18: X C[0] T[1]
New State Vector:
  |010⟩ : -0.5000 (P = 0.250000)
  |011⟩ : 0.5000 (P = 0.250000)
  |110⟩ : 0.5000 (P = 0.250000)
  |111⟩ : -0.5000 (P = 0.250000)
--> Applying Step 9/11: L19: H C[] T[1]
New State Vector:
  |000⟩ : -0.3536 (P = 0.125000)
  |001⟩ : 0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : 0.3536 (P = 0.125000)
  |101⟩ : -0.3536 (P = 0.125000)
  |110⟩ : -0.3536 (P = 0.125000)
  |111⟩ : 0.3536 (P = 0.125000)
--> Applying Step 10/11: L20: X C[] T[0,1]
New State Vector:
  |000⟩ : -0.3536 (P = 0.125000)
  |001⟩ : 0.3536 (P = 0.125000)
  |010⟩ : 0.3536 (P = 0.125000)
  |011⟩ : -0.3536 (P = 0.125000)
  |100⟩ : 0.3536 (P = 0.125000)
  |101⟩ : -0.3536 (P = 0.125000)
  |110⟩ : -0.3536 (P = 0.125000)
  |111⟩ : 0.3536 (P = 0.125000)
--> Applying Step 11/11: L21: H C[] T[0,1]
New State Vector:
  |110⟩ : -0.7071 (P = 0.500000)
  |111⟩ : 0.7071 (P = 0.500000)
Final State Vector:
  |110⟩ : -0.7071 (P = 0.500000)
  |111⟩ : 0.7071 (P = 0.500000)

cliq> show 0,1
|11> 1.000000

cliq> run 1000
Shots: 1000
Qubits: 3
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  111         503      0.503000
  110         497      0.497000

cliq> draw
Circuit: 3 qubits, 11 steps (all applied)

       1    2    3    4    5    6    7    8    9    10   11
q0 ─────────────┤H├───●───┤H├──┤X├────────●────────┤X├──┤H├───
                      │                   │
q1 ─────────────┤H├───●───┤H├──┤X├──┤H├───⊕───┤H├──┤X├──┤H├───
                      │
q2 ───┤X├──┤H├────────⊕───────────────────────────────────────

Legend: ● control   ⊕ NOT target

cliq> exit
Exiting.
```

`show 0,1` says `|11> 1.000000`: the answer 3 (binary `11`) with 100% certainty. In the shot
table the first two digits are always `11`. The third digit is the helper qubit, which is
random and not part of the answer. Change `DEFINE SECRET = 3` to 0, 1 or 2 and run it again:
the search always finds the new secret.

### 16.3 Project: a GHZ state, then make it noisy

**The story.** A GHZ state is a Bell pair with more qubits: four qubits that are either all 0
or all 1. We build it with a loop and a macro, so changing `N` makes it bigger. Then we run the
same circuit on a "shaky" computer to see how errors creep in.

Features used: `DEFINE`, `MACRO`, `for` with a variable, index maths, `draw`, `show`,
`run <shots>` and `NOISE`.

```cliq
# GHZ state: N qubits that are "all 0" or "all 1" together
DEFINE N = 4

# Copy qubit (q-1) onto qubit q
MACRO LINK [q]:
    X [q-1] [q]
end

H [0]
for i [range(1,N)]:
    LINK [i]
endfor
```

```text
$ cliq 25-ghz.cliq
Defined: N = 4
Defined Macro: LINK

cliq> run
Running from step 1 to end...
--> Applying Step 1/7: L9: H C[] T[0]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1000⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/7: L10: [for] i=1 (iteration 1/3)
  [for] i=1 (iteration 1/3)
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1000⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/7: L6: X C[0] T[1]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1100⟩ : 0.7071 (P = 0.500000)
--> Applying Step 4/7: L10: [for] i=2 (iteration 2/3)
  [for] i=2 (iteration 2/3)
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1100⟩ : 0.7071 (P = 0.500000)
--> Applying Step 5/7: L6: X C[1] T[2]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1110⟩ : 0.7071 (P = 0.500000)
--> Applying Step 6/7: L10: [for] i=3 (iteration 3/3)
  [for] i=3 (iteration 3/3)
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1110⟩ : 0.7071 (P = 0.500000)
--> Applying Step 7/7: L6: X C[2] T[3]
New State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1111⟩ : 0.7071 (P = 0.500000)
Final State Vector:
  |0000⟩ : 0.7071 (P = 0.500000)
  |1111⟩ : 0.7071 (P = 0.500000)

cliq> draw
Circuit: 4 qubits, 7 steps (all applied)

       1   2 i=1 3   4 i=2 5   6 i=3 7
q0 ───┤H├──┊─────●───┊─────────┊──────────
           ┊     │   ┊         ┊
q1 ────────┊─────⊕───┊─────●───┊──────────
           ┊         ┊     │   ┊
q2 ────────┊─────────┊─────⊕───┊─────●────
           ┊         ┊         ┊     │
q3 ────────┊─────────┊─────────┊─────⊕────

Legend: ● control   ⊕ NOT target   ┊ for iteration

cliq> show 0,3
|00> 0.500000
|11> 0.500000

cliq> run 1000
Shots: 1000
Qubits: 4
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  1111         503      0.503000
  0000         497      0.497000

cliq> exit
Exiting.
```

Only `0000` and `1111`, as promised. Now the noisy version, which is the same file with one
extra line at the top:

```cliq
# The same GHZ circuit, on a "shaky" computer
NOISE DEP = 0.03
DEFINE N = 4

MACRO LINK [q]:
    X [q-1] [q]
end

H [0]
for i [range(1,N)]:
    LINK [i]
endfor
```

```text
$ cliq 26-ghz-noisy.cliq
Noise depolarization set to: 0.029999999329447746
Defined: N = 4
Defined Macro: LINK

cliq> run 1000
Shots: 1000
Qubits: 4
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  0000         471      0.471000
  1111         436      0.436000
  1000          19      0.019000
  0111          15      0.015000
  1011          10      0.010000
  1100          10      0.010000
  0100          10      0.010000
  1110           8      0.008000
  0011           6      0.006000
  0001           6      0.006000
  1101           5      0.005000
  0010           3      0.003000
  0110           1      0.001000

cliq> exit
Exiting.
```

About 9% of the runs now give "broken" answers like `0111` or `1110`. This is the same problem
real quantum computers face, and why scientists work so hard on error correction. Try
`NOISE DEP = 0.1` and watch the broken answers grow.

### 16.4 Project: VQE for two magnets

**The story.** Two tiny magnets (spins) sit next to each other. Their energy rule is
`X0 X1 + Y0 Y1 + Z0 Z1` (this is the famous *Heisenberg* model). What arrangement has the
lowest energy, and how low is it? Physics says −3, reached when the two spins point opposite
ways in a special entangled state. Let's see if VQE finds it.

Features used: `--vqe`, several `@` knobs, a controlled gate, a three-part Hamiltonian, the
JSON file.

```cliq
# A small "trial circuit" with 4 knobs for two qubits
Ry(@) [0]
Ry(@) [1]
X [0] [1]
Ry(@) [0]
Ry(@) [1]
```

```text
$ cliq 22-vqe-two-qubits.cliq --vqe
=== VQE Mode ===
Circuit Analysis:
  Number of qubits: 2
  Number of parameters (@): 4
  Measurements found: ✓ No

Enter Hamiltonian (e.g., "Z0 Z1 + 0.5*X0 X1"):
> X0 X1 + Y0 Y1 + Z0 Z1
Number of iterations:
> 200
Number of shots:
> 4000
Output JSON file:
> heis.json

🚀 Starting VQE optimization...

=== VQE Final Results ===
Optimized Energy: -3.00000000
Analytical Energy: -3.00000000
Absolute Error: 1.33e-15
Relative Error: 0.000000%
Shot Estimate (4000 shots): -3.000000 ± 0.000000
Iterations: 100
Execution Time: 0 ms
Results saved to: heis.json
========================
```

VQE reached −3.00000000, the exact answer. The four best knob values are in `heis.json`:

```text
$ grep -E '"optimized_parameters"|"final_circuit"' heis.json
  "optimized_parameters": [-1.570796326387473, 3.141592654754094, -0.6836921538277219, 5.59949314962424],
  "final_circuit": "Ry(-1.570796) [] [0]\nRy(3.141593) [] [1]\nX [0] [1]\nRy(-0.683692) [] [0]\nRy(5.599493) [] [1]",
```

### 16.5 Project: the full tour on one circuit

This session uses almost every prompt command on the Bell pair, in the order you would use
them while exploring a new circuit:

```text
$ cliq 02-bell.cliq

cliq> draw
Circuit: 2 qubits, 2 steps (none applied yet, dotted)

       1    2
q0 ┄┄┄┤H├┄┄┄●┄┄┄┄
            │
q1 ┄┄┄┄┄┄┄┄┄⊕┄┄┄┄

Legend: ● control   ⊕ NOT target   ┄ not applied yet

cliq> f
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> draw
Circuit: 2 qubits, 2 steps (1 applied, dotted from step 2)

       1    2
q0 ───┤H├─┄┄●┄┄┄┄
            │
q1 ───────┄┄⊕┄┄┄┄

Legend: ● control   ⊕ NOT target   ┄ not applied yet

cliq> f
--> Applying Step 2/2: L3: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> show 1
|0> 0.500000
|1> 0.500000

cliq> b
<-- Reverting Step 2: L3: X C[0] T[1]
Restored State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> state
Current step: 2/2
Next operation: L3: X C[0] T[1]
State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)

cliq> r
Circuit reset to initial state.
  |00⟩ : 1.000 (P = 1.000000)

cliq> frun
Time elapsed: 0.004 ms (0.000 s)

cliq> state
Current step: 3/2
At end of circuit.
State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> run 500
Shots: 500
Qubits: 2
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  11         271      0.542000
  00         229      0.458000

cliq> rrun
Running from step 1 to end...
--> Applying Step 1/2: L2: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/2: L3: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)
Final State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)

cliq> draw
Circuit: 2 qubits, 2 steps (all applied)

       1    2
q0 ───┤H├───●────
            │
q1 ─────────⊕────

Legend: ● control   ⊕ NOT target

cliq> quit
Exiting.
```

Notice how `draw` always shows the whole circuit: at the start every wire is dotted, after one
`f` the H stands on a solid wire and the CNOT is still dotted, and after `rrun` it is all
solid.

---

## 17. Working with other tools: OpenQASM and JSON

**OpenQASM** is the plain-text circuit format that most quantum tools read and write: Qiskit,
Cirq, Braket, and real quantum computers. CLIQ reads and writes it too, so you can take a
circuit from another tool, step through it in the `cliq>` prompt, and compare the answers.

### 17.1 Open an OpenQASM file

A file whose name ends in `.qasm` is read as OpenQASM (2.0 or 3.0). Everything else works the
same as with a `.cliq` file.

```text
// A Bell pair in OpenQASM 2.0
OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
creg c[2];
h q[0];
cx q[0], q[1];
measure q -> c;
```

```text
$ CLIQ_SEED=1 cliq 29-bell.qasm

cliq> run
Running from step 1 to end...
--> Applying Step 1/3: L6: H C[] T[0]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |10⟩ : 0.7071 (P = 0.500000)
--> Applying Step 2/3: L7: X C[0] T[1]
New State Vector:
  |00⟩ : 0.7071 (P = 0.500000)
  |11⟩ : 0.7071 (P = 0.500000)
--> Applying Step 3/3: L8: MEASURE T[0,1]
  Measured qubit [0] = 0
  Measured qubit [1] = 0
New State Vector:
  |00⟩ : 1.000 (P = 1.000000)
Final State Vector:
  |00⟩ : 1.000 (P = 1.000000)

cliq> exit
Exiting.
```

The labels `L6`, `L7` and `L8` are lines of the `.qasm` file itself: `h q[0];` is on line 6.

To run the file, CLIQ first turns it into CLIQ text. To see that text, use `--to-cliq`:

```text
$ cliq 29-bell.qasm --to-cliq
# Imported from OpenQASM 2.0 by cliq: 2 qubit(s)
# qubits: q = 0..1
# counts are over the qubits here: CLIQ's MEASURE has no classical bits
H [] [0]
X [0] [1]
MEASURE [0,1]
```

Save it with `cliq 29-bell.qasm --to-cliq > bell.cliq` and you have a CLIQ circuit to edit.
A file with another ending can be read as OpenQASM with `--qasm`: `cliq --qasm circuit.txt`.

**Qubit numbers.** Registers are numbered one after the other, in the order they are declared:
with `qreg a[2]; qreg b[3];`, `a[0]` and `a[1]` are CLIQ qubits 0 and 1, and `b[0]` to `b[2]`
are qubits 2 to 4. The comment at the top of the converted text says so.

**Counting bits.** An OpenQASM program says where each result goes: `measure q[0] -> a[1];` writes
what qubit 0 showed into bit 1 of the register `a`. These bits are ordinary bits, like boxes for
the answers. When a program uses them, `run <shots>` counts the bits, not the qubits:

```text
// Measuring into two registers, and not in qubit order
OPENQASM 2.0;
include "qelib1.inc";
qreg q[3];
creg a[2];
creg b[1];
x q[0];
h q[1];
measure q[0] -> a[1];
measure q[1] -> b[0];
```

```text
$ cliq 31-bits.qasm

cliq> run 1000
Shots: 1000
Qubits: 3
Bits: a[0..1] b[0]
Results:
  bitstring  count  probability
  ---------  ----------  ------------
  01 1         518      0.518000
  01 0         482      0.482000

cliq> exit
Exiting.
```

The line `Bits: a[0..1] b[0]` says how to read a row: the register `a`, bit 0 first, then a space,
then `b`. Qubit 0 is always 1 and went into `a[1]`. Qubit 1 is the coin, and went into `b[0]`.
Nothing was written into `a[0]`, so it stays 0. Qubit 2 was never measured, so it is not there.

When a program measures nothing, CLIQ counts its qubits, as it does for every `.cliq` file. The text
that `--to-cliq` prints is a CLIQ circuit too, and `MEASURE` has no bits to write into, so its
qubits are counted.

**What CLIQ understands** in an OpenQASM file:

* `OPENQASM 2.0;` or `OPENQASM 3.0;`, and `include "qelib1.inc";` or `include "stdgates.inc";`
* registers: `qreg`/`creg` (2.0), `qubit[n]`/`bit[n]` (3.0), and physical qubits `$0`, `$1`
* every gate of `qelib1.inc` and `stdgates.inc` (`h`, `cx`, `ccx`, `u3`, `cu`, `crz`, `rxx`,
  `c3x`, `rccx`, ...), plus `iswap`, `ryy`, `ecr`, `rzx` and `dcx`
* your own `gate` definitions, with angles and any number of qubits
* the OpenQASM 3 gate modifiers `ctrl @`, `ctrl(n) @`, `negctrl @`, `inv @` and `pow(k) @`
  (whole `k`), and `gphase(angle)`
* `measure q -> c;` and `c = measure q;`, also on whole registers
* `if (c == 3) ...` (2.0), and `if`, `else` and `while` on measured bits with `==`, `!=`,
  `&&`, `||` and `!` (3.0)
* `barrier` (ignored), and angles with `pi`, `tau`, `euler`, `+ - * / ^` and `sin`, `cos`,
  `tan`, `exp`, `ln`, `sqrt`, `asin`, `acos`, `atan`

A program can have up to 100,000 qubits and 100,000 classical bits in all; more is an error that
names the line. (Results for more than 24 qubits need one of the backends of 17.5. At the prompt, the bits
count towards the 1 GB of states that `b` can go back to, see chapter 6.)

Anything else stops with an error that names the line and the part CLIQ does not support:
`reset`, `for` loops, classical variables (`int`, `float`, ...), subroutines (`def`), timing
(`delay`, `box`), `opaque` gates and other include files.

```text
$ cliq reset.qasm
Error: OpenQASM line 3: 'reset' is not supported by CLIQ's OpenQASM import
(exit code 1)
```

One more rule is about `if` and `while`. They look at the **last** outcome of each qubit, not at
the bits. So an `if` that reads a bit is refused when that bit's qubit has been measured again
(into another bit) since, because CLIQ could no longer tell the two outcomes apart. (The table of
`run <shots>` does keep both.)

### 17.2 Turn a CLIQ circuit into OpenQASM

`--to-qasm` prints a circuit as OpenQASM 3.0, and `--to-qasm2` as OpenQASM 2.0. The circuit can
come from a `.cliq` or a `.qasm` file.

```text
$ cliq 28-standard-gates.cliq --to-qasm
OPENQASM 3.0;
include "stdgates.inc";
gate iswap a, b { s a; s b; h a; cx a, b; cx b, a; h b; }
gate rzz(theta) a, b { cx a, b; rz(theta) b; cx a, b; }
qubit[3] q;
h q[0];
sdg q[0];
sx q[1];
U(pi/2, 0, pi) q[2];
cp(pi/4) q[0], q[2];
iswap q[0], q[1];
rzz(pi/3) q[1], q[2];
```

Gates that the include file does not have (`iswap`, and `rzz` in 3.0) come with their
definition, so any OpenQASM reader can run the file. CLIQ recognises these definitions when it
reads the file back, and turns them into its own gates again.

A `.qasm` program keeps its own registers in the export, so the new file counts the same bits. A
register whose name means something else there (`q`, a gate, a word of OpenQASM 3) gets another
name, and a warning says which.

A few things cannot be written as OpenQASM, and `--to-qasm` says which line holds them:

* a `MATRIX:` gate on several qubits (OpenQASM has no way to write a matrix). A `MATRIX:` gate
  on one qubit is fine: it is written as `U(..)` with its phase.
* VQE `@` parameters (run the VQE first, then write the angles in)
* `break` and `continue`
* `NOISE` settings are left out, with a warning, because OpenQASM has no noise.

OpenQASM 2.0 can say less than 3.0. It has no `while`, its `if` takes one gate and compares a
whole register, and it can only control a few gates with two or more controls (`ccx`, `c3x`,
`c4x`, `c3sqrtx`). So when the circuit has an `if`, `--to-qasm2` gives each qubit of a `.cliq`
circuit its own one-bit register. A `.qasm` program keeps its registers, unless one of them has
several bits: then each bit gets a register (`c0`, `c1`, ...), and CLIQ says so. What 2.0 cannot
hold stops with an error, and so does a measurement whose result is not kept (`measure q[0];`).

```text
$ cliq 30-teleport.qasm --to-qasm2
Warning: OpenQASM 2 compares whole registers, so every bit of the program has a register of its own here: c0, c1, ...
OPENQASM 2.0;
include "qelib1.inc";
qreg q[3];
creg c0[1];
creg c1[1];
ry(1.1) q[0];
h q[1];
cx q[1], q[2];
cx q[0], q[1];
h q[0];
measure q[0] -> c0[0];
measure q[1] -> c1[0];
if(c1==1) x q[2];
if(c0==1) z q[2];
```

### 17.3 Results for other programs: `--json`

`--json` runs the whole circuit once and prints the result as JSON, a format every programming
language can read. Add `--shots N` to also run it `N` times and count the outcomes, and
`--seed N` to get the same luck every time.

```text
$ cliq 02-bell.cliq --json --shots 1000 --seed 42 --qiskit-order
{
  "cliq_version": "2.7.0",
  "qubits": 2,
  "bit_order": "qiskit",
  "seed": 42,
  "statevector": [[0.7071067811865476, 0.0], [0.0, 0.0], [0.0, 0.0], [0.7071067811865476, 0.0]],
  "probabilities": [0.5000000000000001, 0.0, 0.0, 0.5000000000000001],
  "marginals": [[0.5000000000000001, 0.5000000000000001], [0.5000000000000001, 0.5000000000000001]],
  "measured": {},
  "shots": 1000,
  "counts": {"00": 497, "11": 503},
  "marginal_counts": [[497, 503], [497, 503]]
}
```

* `statevector` is the final state, one `[real, imaginary]` pair per basis state, with every
  digit. `probabilities` has the chance of each basis state, in the same order.
* `measured` lists the outcome of each qubit measured during that one run (by qubit number).
  With measurements in the circuit, the state vector is the state after them: one possible
  run, not an average.
* `marginals` has each qubit on its own: `[chance of 0, chance of 1]` for qubit 0, then
  qubit 1, and so on (what `show 0`, `show 1`, ... print).
* `counts` (with `--shots`) has how often each bitstring came out of the `N` runs, and
  `marginal_counts` how often each qubit on its own came out `0` and `1`.
* `registers` is only there for an OpenQASM program that measures into bits. Then `counts` and
  `memory` are about those bits (17.1), and `registers` names them: for `31-bits.qasm` it is
  `[{"name": "a", "size": 2}, {"name": "b", "size": 1}]`, with counts such as
  `{"01 0": 507, "01 1": 493}`. With `--qiskit-order` they look exactly like the counts that
  Qiskit prints. `marginal_counts`, `marginals` and `--qubits` stay about qubits. `--density` only
  knows the end of the circuit, so with `--shots` it stops with an error when a gate changes a
  qubit after its measurement. Being a control, or getting a gate like `Z` or `T`, is fine.
* `seed` is the seed the run used. Every random choice (measurements in the circuit, noise
  and the shots) comes from it. Without `--seed`, CLIQ uses `CLIQ_SEED` if it is set and a
  fresh seed otherwise, and still reports it, so any run can be repeated exactly by passing
  that number back with `--seed`.
* `--noise FILE` adds the noise rates of a file to the circuit's own, and a noisy circuit run
  with a seed can be repeated the old way with `--legacy-seed`
  ([chapter 13](#13-a-shaky-computer-noise)).
* **Bit order.** CLIQ writes qubit 0 on the left: `|10⟩` means qubit 0 is 1. Qiskit writes
  qubit 0 on the right. `--bit-order q0-right` (or `--qiskit-order`) turns the bitstrings
  around and orders the state vector the way Qiskit's `Statevector` does, so the two can be
  compared number by number. `--bit-order q0-left` is the default.

For example, in Python with Qiskit:

```python
import json, subprocess
import numpy as np
from qiskit import QuantumCircuit, qasm2
from qiskit.quantum_info import Statevector

qc = QuantumCircuit(3)
qc.h(0); qc.cx(0, 1); qc.u(0.3, 1.1, -0.7, 2); qc.iswap(1, 2)
open("c.qasm", "w").write(qasm2.dumps(qc))

out = json.loads(subprocess.run(["cliq", "c.qasm", "--json", "--qiskit-order"],
                                capture_output=True, text=True, check=True).stdout)
cliq = np.array([complex(re, im) for re, im in out["statevector"]])
print(np.allclose(cliq, Statevector(qc).data))   # True
```

CLIQ's gates use the same matrices as Qiskit, global phase included, so the state vectors
match exactly (to about 15 digits), not just up to a phase. The script
`experiments/qasm_qiskit_check.py` checks this on 200 random circuits over Qiskit's standard
gates, in both OpenQASM versions and back again.

### 17.4 Measurement tools: `--expect`, `--qubits`, `--memory`

`--expect` prints expectation values from the command line, exactly like the `expect` prompt
command (chapter 6), for the final state of the circuit. Give it as many times as you like:

```text
$ cliq 02-bell.cliq --expect ZZ --expect "XX - YY + 0.5*Z0"
<ZZ> = 1
<XX - YY + 0.5*Z0> = 2
        +1 * <X0 X1> = 1
        -1 * <Y0 Y1> = -1
      +0.5 * <Z0>    = 0
```

Put the observable in quotes when it has spaces. Together with `--json`, the values go into the
JSON instead, with every digit. Three more options add to the JSON, and one takes away:

* `--qubits 1` (or `--qubits 2,0`, any list) adds a `subset` with the chances over just those
  qubits, in the order you list them, and with `--shots` their counts.
* `--memory` (with `--shots`) lists every shot's bitstring in the order they came out.
* `--seed N` makes all of it repeatable.
* `--no-state` leaves out `statevector` and `probabilities`. They hold 2^n numbers each, which
  at 24 qubits is a 285 MB document; when you only want the expectation values, counts or
  marginals, this keeps the JSON small and fast.

```text
$ cliq 02-bell.cliq --json --expect ZZ --qubits 1 --shots 8 --memory --seed 42
{
  "cliq_version": "2.7.0",
  "qubits": 2,
  "bit_order": "q0_leftmost",
  "seed": 42,
  "statevector": [[0.7071067811865476, 0.0], [0.0, 0.0], [0.0, 0.0], [0.7071067811865476, 0.0]],
  "probabilities": [0.5000000000000001, 0.0, 0.0, 0.5000000000000001],
  "marginals": [[0.5000000000000001, 0.5000000000000001], [0.5000000000000001, 0.5000000000000001]],
  "measured": {},
  "expectations": [
    {"observable": "ZZ", "value": 1.0000000000000002, "terms": [{"pauli": "Z0 Z1", "coeff": 1.0, "value": 1.0000000000000002}]}
  ],
  "subset": {
    "qubits": [1],
    "probabilities": [0.5000000000000001, 0.5000000000000001],
    "counts": {"0": 4, "1": 4}
  },
  "shots": 8,
  "counts": {"00": 4, "11": 4},
  "marginal_counts": [[4, 4], [4, 4]],
  "memory": ["11", "00", "00", "11", "11", "00", "00", "11"]
}
```

Things to know:

* Expectation values are exact: they come from the state vector, not from shots. With
  measurements or `NOISE` in the circuit, the state is the one from that single run (the
  `measured` outcomes), so the value belongs to that run. Use `--seed` to pick the run.
* With `--bit-order q0-right`, compact strings are read the Qiskit way too: the **rightmost**
  letter is qubit 0, as in Qiskit's `SparsePauliOp("ZI")`. Numbered factors such as `Z0` mean
  the same qubit in both orders, so they are the safe choice when you mix tools.
* `experiments/expect_qiskit_check.py` checks `--expect`, `marginals` and `subset` against
  Qiskit's `Statevector.expectation_value` and `probabilities` on 200 random circuits.

### 17.5 Big circuits: `--backend stabilizer` and `--backend mps`

The state vector holds 2^n numbers, so it stops at 24 qubits. Two other backends take circuits
that are wider, when the circuit is special enough. They run with `--json` or `--expect`, and
only then do they lift the 24-qubit limit (qubit numbers up to 99999).

**Stabilizer** (`--backend stabilizer`) runs circuits made only of Clifford gates: `H`, `S`,
`Sdg`, `X`, `Y`, `Z`, `SX`, `CX`/`CY`/`CZ` (one control), `SWAP`, `ISWAP`, `Rz(pi/2)` and so on;
a gate is accepted when it turns Pauli operators into Pauli operators, whatever it is called.
A GHZ state on 2000 qubits takes 0.2 seconds:

```bash
cliq ghz2000.cliq --backend stabilizer --json --shots 1000 --no-state
cliq ghz2000.cliq --backend stabilizer --expect "Z0 Z1999"        # prints <Z0 Z1999> = 1
```

The JSON has `stabilizers` (one `+XX`/`-ZY...` string per generator, leave them out with
`--no-state`), `marginals`, `counts` and `memory`. Measurements and `if`/`while` blocks work
(each shot then runs the whole circuit). A gate that is not Clifford (`T`, `Rz(0.3)`, a
Toffoli) stops the run with a message that names its line.

**MPS** (`--backend mps`) keeps the state as a chain of small tensors, so cost grows with how
entangled the state is, not with the number of qubits. Any gate works, including controls on
distant qubits (up to 8 qubits per gate with its controls). `--bond-dim N` limits the chain's
bond dimension (default 1024) and `--cutoff X` drops the smallest Schmidt values while the lost
weight stays below `X` (default 1e-16). The JSON says what that cost:

```bash
cliq chain.cliq --backend mps --bond-dim 16 --json --no-state --shots 100
#   "max_bond": 16, "truncation_error": 0.0213, "fidelity_estimate": 0.9788
```

With 20 qubits or fewer the JSON also has the state vector (to compare with the default
backend), and with no truncation it equals it to 1e-14. `--expect` uses the chain directly.
With shots that run the circuit one by one (noise or measurements), `truncation_error`,
`fidelity_estimate` and `max_bond` are the worst of all those runs.

Things to know: both take `NOISE` ([chapter 13](#noise-on-large-circuits)), but neither takes
`--density`, `--mitigate` or `--qubits`; with `--seed` both repeat exactly; the OpenQASM import and `--bit-order` work as before.
`experiments/backend_qiskit_check.py` compares both with Qiskit (and Stim when installed), and
`benchmarks/backends.py` times them.

### 17.6 Speed: threads, SIMD and gate fusion

`frun`, `--json` and `--expect` run the whole circuit in one go, and for bigger circuits CLIQ
makes that fast in three ways. None of them changes the answer (results agree with the
gate-by-gate run to about 1e-17):

* **Gate fusion.** From 12 qubits (`frun`) or 14 (`--json`), neighbouring gates are merged into
  blocks of up to 4 qubits (5 past 20 qubits) and applied in one pass over the state.
  `CLIQ_FUSION=0` turns it off; `CLIQ_FUSION=2` to `5` sets the block size.
* **SIMD.** On CPUs with AVX2 and FMA the gate loops use them. `CLIQ_NO_SIMD=1` uses the plain
  loops.
* **Threads.** From 2^17 amplitudes (17 qubits) the state is split across all logical CPUs, and
  VQE runs its starts in parallel. `CLIQ_THREADS=N` sets the count (`1` for a single thread).

Stepping with `forward`/`backward` is unchanged: it applies one gate at a time so you can watch
it. Measured numbers against Qiskit Aer, Cirq, qsim and Qulacs are in
[`benchmarks/RESULTS.md`](../benchmarks/RESULTS.md).

---

## 18. Editors, Python, and the guide book

CLIQ comes with tools around the command line.

### 18.1 VS Code

The extension in [`editors/vscode`](../editors/vscode/README.md) colours `.cliq` files, adds
snippets (type `bell`, `ghz`, `for`, `macro`, `vqe`, then Tab) and talks to `cliq lsp` for
underlined mistakes as you type, hover help for every gate, completion, an outline of your
`DEFINE`s and `MACRO`s, and go to definition. It also adds commands, found by typing `CLIQ` in
the command palette:

| Command | What it does |
|---|---|
| Run File (the play button, `Ctrl+Alt+R`) | opens the file in the stepping `cliq>` prompt in a terminal |
| Run with Backend... | runs with the state vector, density matrix, stabilizer or MPS simulator, VQE, or error mitigation, and prints the results |
| Show as OpenQASM | opens the circuit as OpenQASM 3 beside the editor |
| Estimate Memory, Time and Cost | opens `cliq estimate` (simulator and hardware estimates) beside the editor |
| Check for a Quantum Device (dry run) | opens `cliq preflight` for an IBM, IonQ or Braket device; nothing is submitted (19.2) |
| List Quantum Devices, Show Tokens, Explain Circuit, Show Circuit Statistics | open `cliq devices`, `cliq tokens`, `cliq explain` and `cliq stats` |
| Noise Report (ideal against noisy) | opens `cliq noise` for the file (chapter 13) |
| Check the CLIQ Installation | opens `cliq doctor` (the version, `curl`, which providers have credentials) |
| Check Exercise | grades the open file with `cliq check` (see 18.4) |
| Open Circuit Builder | click and drag gates onto the wires of the open file, in a panel beside it (see 18.3) |

Install it from the Marketplace with `code --install-extension 7Abdoman7.cliq-lang`, or build it
with `cd editors/vscode && npm install && npm run package`, then
`code --install-extension cliq-lang.vsix`. It needs `cliq` on your PATH (or the setting
`cliq.server.path`).

### 18.2 Any editor: `cliq lsp`

`cliq lsp` is a Language Server Protocol server on standard input and output. It also has the
requests the circuit builder uses to describe a circuit as a diagram and to edit its text. Point your
editor's LSP client at that command for `.cliq` files (Neovim's `vim.lsp.start`, Emacs's
`eglot`, Helix, Sublime LSP, ...). It reports the same errors and warnings the compiler gives,
with the line and column.

### 18.3 The browser playground

[`editors/playground`](../editors/playground/README.md) compiles CLIQ to WebAssembly: an editor
with live diagnostics, the state vector, shot counts and OpenQASM export, all in a web page with
no server. It also runs OpenQASM 2 and 3 you paste into it, and shows the circuit in CLIQ. Open it at <https://cliqlang.org/playground/>. To run your own copy, run
`editors/playground/build.sh`, then serve the `web/` folder with any static file server.

**Build by clicking.** You do not have to type the gates. The playground has a **Circuit
builder** above its editor, the guide book on the website has a **Build by clicking** button on
each editor, and VS Code has `CLIQ: Open Circuit Builder`. Pick a gate and click a wire, or drag
it there. You can move, copy and delete gates, change an angle, make your own gate from a matrix,
undo, and step through the circuit with a slider. The CLIQ text is still your circuit: each
click edits only the lines it needs, so your comments stay. Gates made by loops, `if`, `while`,
`WITH`, `ORACLE` or macros are shown locked; change those in the text. It takes CLIQ circuits,
not OpenQASM, up to 1024 qubits. The playground simulates up to 22 qubits: a wider circuit is
still drawn, and with a `CHIP` line still mapped, but has no results there. A browser cannot
open chip files (19.9), so write the pairs as `CHIP links 0-1, 1-2`.

### 18.4 The guide book and `cliq check`

The [guide book](../book/README.md) is a course from one qubit to VQE with 37 exercises. You
write a circuit in a starter file and grade it:

```text
$ cliq check 5.1-bell.cliq        # the starter file: no gates yet
Exercise 5.1: A Bell pair
✗ Not yet.
  The circuit has no gates yet. Write your answer below the comments in the file.
Hint 1 of 2: Put qubit 0 in a superposition, then copy its value onto qubit 1 with a controlled X.
  (cliq check 5.1-bell.cliq --hint 2 for the next one)
$ cliq check 5.1-bell.cliq        # after you add H [0] and X [0] [1]
Exercise 5.1: A Bell pair
✓ Passed
$ cliq check --list               # all 37 exercises
$ cliq check 5.1-bell.cliq --hint 2   # the next hint when it does not pass
```

The file says which exercise it is on a line like `# exercise: 5.1`.

### 18.5 Python and Jupyter

The [`python/`](../python/README.md) package runs CLIQ, OpenQASM, Qiskit and Cirq circuits on the
same simulator from Python, with the same seeds and numbers as `cliq --json`:

```python
import cliq
r = cliq.run("H [0]\nX [0] [1]\n", shots=1000, seed=7)
r.counts, r.expectation("Z0 Z1")
```

Install it with `pip install cliq-lang`. A circuit can also be the path of a `.cliq` or `.qasm` file,
which `cliq.load` reads. Text that starts with `OPENQASM` is read as OpenQASM, and `cliq.from_qasm`
reads any OpenQASM text. `cliq.to_qasm` writes it back.
`cliq.from_qiskit`, `cliq.to_qiskit` and `cliq.from_cirq` convert circuits of those libraries.
When such a circuit measures into bits, `r.counts` counts its bits, as in 17.1, and `r.registers`
names them. With `bit_order="qiskit"` the counts have the same keys as Qiskit's own, and
`cliq.to_qasm` and `cliq.to_qiskit` keep the registers.
When one number or array is enough, `cliq.statevector`, `cliq.probabilities` and
`cliq.expectation` return just that.

The other simulators of 17.5 and the exact noise of `--density` are `cliq.simulate`:

```python
noisy = "H [0]\nX [0] [1]\nNOISE DEP = 0.1\nH [1]\n"
cliq.simulate(noisy, backend="density", expect="Z0 Z1").purity
cliq.simulate("ghz.cliq", backend="stabilizer", shots=100, state=False).counts
```

`cliq.run` and `cliq.simulate` take `noise="device.noise"` (the file of chapter 13) and
`legacy_seed=True`, as the command line takes `--noise` and `--legacy-seed`. `cliq.simulate` also
takes `mitigate="readout,zne"` and, for the stabilizer backend, `approximate=True`, and
`cliq.mitigate(circuit, "Z0 Z1")` returns the raw and corrected values (chapter 13).

VQE mode is `cliq.vqe`. `cliq.uccsd`, `cliq.maxcut` and `cliq.hamiltonian` make the circuits and
Hamiltonians that `cliq ansatz` and `cliq hamiltonian` print:

```python
r = cliq.vqe("Ry(@) [0]\n", "Z0 + 0.5*X0", iterations=100)
r.energy, r.exact_energy, r.theta

ham, qaoa = cliq.maxcut("0-1,1-2,2-3,3-0", layers=2)
cliq.vqe(qaoa, ham).energy          # minus the biggest cut
```

The hardware commands of chapter 19 are there too, as `cliq.hardware`: `preflight`, `run`,
`devices`, `device`, `job`, `jobs`, `login`, `logout`, `credentials`, and the helpers `tokens`,
`stats`, `estimate`, `explain` and `doctor`. They run the same code as the commands, and `run`
sends nothing unless it is given `confirm=True`:

```python
from cliq import hardware
hardware.preflight(src, "ionq:simulator").summary()        # sends nothing
hardware.run(src, "ionq:simulator", confirm=True).result.counts
```

`cliq.mapping(circuit, chip=None, map=None, minimize="swaps", compare=False)` places a circuit on a chip and counts the SWAPs, and `cliq.chips()` lists the chips. `to_qasm(..., mapped=True)` and `hardware.run` / `hardware.preflight` take `minimize=` too.

`chip=` also takes what you already have: pairs of qubits (a list, set or numpy array), a Qiskit
`CouplingMap` or backend, a pytket `Architecture`, or the path of a chip file (19.9). `map=` also
takes a list, such as Qiskit's `initial_index_layout()`, or the path of a `.json` layout, and
`mapping(...).mapping` is a list you can give Qiskit as `initial_layout`.
`cliq.check_routed(circuit, chip)` checks a circuit that is already on chip qubits, for example
one that Qiskit transpiled:

```python
from qiskit import QuantumCircuit, transpile
from qiskit.transpiler import CouplingMap
import cliq

qc = QuantumCircuit(3)
qc.h(0)
qc.cx(0, 2)
line = CouplingMap.from_line(5)
done = transpile(qc, coupling_map=line, basis_gates=["rz", "sx", "x", "cx"], seed_transpiler=1)
report = cliq.check_routed(done, line)
report.ok, report.two_qubit_gates, report.off_link       # (True, 1, [])
cliq.mapping(qc, chip=line, map=done.layout.initial_index_layout()).swaps
```

A circuit given as a path, or read with `cliq.load`, finds the chip file its `CHIP file` line
names; source text on its own has no folder to look in.

---

## 19. Real quantum hardware

Everything so far ran on a simulator: your computer pretending to be a quantum computer. CLIQ can
also send a circuit to a real one. It supports three services, each of which has its own sign-up:

| Service | Devices | Name to use |
|---|---|---|
| IBM Quantum | superconducting chips of 100+ qubits (`ibm_fez`, `ibm_torino`, ...) | `ibm:ibm_fez` |
| IonQ | trapped-ion machines (`qpu.forte-1`) and a free cloud simulator | `ionq:qpu.forte-1`, `ionq:simulator` |
| Amazon Braket | IonQ, Rigetti, IQM, AQT chips and on-demand simulators, through AWS | `braket:sv1`, or a device ARN |

**Status:** tested against mock servers with the real `curl`, and run for real on IonQ's free cloud simulator, which is the place to start. IBM Quantum and Amazon Braket have not been run against the live services yet: try Braket's `sv1` (a few cents) first, and report anything that looks wrong.

Nothing is sent to any of them unless you run `cliq run` and answer yes. Everything in 19.1 and 19.2 is free and works offline.

### 19.1 Look at the circuit first

```bash
cliq tokens bell.cliq     # the lexer's view: every token with its line, column and kind
cliq stats bell.cliq      # qubits, gates by name, depth, Clifford or not (--json for scripts)
cliq explain bell.cliq    # the circuit in words, one step at a time
```

`cliq estimate bell.cliq --shots 1000` answers "how big is this and what will it cost?". It prints
the memory and time each simulator backend needs on this machine, then, for a few devices of each
service, the gates the circuit becomes there, the run time and the price. Every number is an
**estimate**: the prices are the services' list prices as of December 2026 (they change and
contracts differ) and the times are rules of thumb. Waiting in a queue cannot be predicted offline;
`--online` (with credentials) asks IonQ for its own estimate and IBM for its queue length.

### 19.2 Check it for a device: `--dry-run`

```bash
cliq run bell.cliq --device ibm:ibm_fez --dry-run
cliq preflight bell.cliq --device ionq:qpu.forte-1      # the same thing
```

A dry run uses no network and no credentials. It checks the circuit against the device (qubits,
shots, gates the device cannot do, connectivity), rewrites it the way it would be sent, and shows
exactly what would be sent: the HTTP method, the address, the body and the program text. It ends
with "Nothing was sent". With `--json` the same report is machine-readable. A device CLIQ has
never seen is checked against the circuit only, and the report says so. For the IBM chips that
`cliq map --chips` lists, CLIQ carries a dated copy of the coupling map, so a dry run already places
the qubits and counts SWAPs; `cliq devices ibm:ibm_fez` (with credentials) saves the device's
current size and connectivity, which then wins over the copy. A `MAP` line in a file whose `CHIP`
is that same device is used, unless you give `--layout`.

### 19.3 Sign in

Each service needs credentials. Put them in the environment:

```bash
export IQP_API_TOKEN=...            # IBM: your API key
export CLIQ_IBM_CRN=crn:v1:...      # IBM: the CRN of your instance (Instances page)
export IONQ_API_KEY=...             # IonQ
export AWS_ACCESS_KEY_ID=...        # Braket (plus AWS_SECRET_ACCESS_KEY)
export CLIQ_BRAKET_S3_BUCKET=amazon-braket-...   # where Braket writes results
```

or save them once with `cliq login ibm` (or `ionq`, `braket`). `cliq login` asks for each value
(hidden as you type on macOS and Linux), and writes `credentials.json` in CLIQ's settings folder
(`~/.config/cliq`, or `%APPDATA%\cliq` on Windows) readable only by you. It is outside any
project, so it cannot be committed by accident. The environment wins over the file. CLIQ never prints a credential
or writes one to a log: `cliq login` with no name shows only the last four characters, and error
messages from the services are scrubbed of them. `cliq doctor` checks the whole setup (add
`--online` to test the credentials), `cliq logout ibm` forgets one.

### 19.4 See the devices

```bash
cliq devices                  # every service you are signed in to (the built-in list for the rest)
cliq devices ionq             # one service
cliq devices ibm:ibm_fez      # one device: qubits, native gates, limits; saves its noise data too
```

### 19.5 Run it

```bash
cliq run bell.cliq --device ionq:simulator --shots 1000
```

CLIQ checks the circuit, shows the report and the estimate, and asks before sending:

```text
Submit this job to qpu.forte-1 now? It may cost about $80.30. [y/N]
```

Without a terminal it refuses unless you add `--yes`, so a script cannot spend money by accident.
(IonQ's free simulator is the one device that is sent without asking.) After the answer it
prints the job id (`ionq:7c1f...`), saves it to a local history, and waits, printing a line each
time the state changes (queued, running, completed), until the result is in. Ctrl-C stops
waiting, not the job. The result is the same table `run 1000` prints at the prompt, or, with
`--json`, the same JSON `cliq --json --shots` prints plus a `hardware` object naming the service,
device and job:

```text
Hardware: IonQ on simulator (job ionq:7c1f...)
Shots: 1000
Qubits: 2
Results:
  bitstring      count   probability
  ---------  ----------  ------------
  00                503      0.503000
  11                497      0.497000
```

Useful options: `--shots N` (default 1000), `--no-wait` (submit and stop), `--timeout SECONDS`
(stop waiting; the job keeps going), `--layout 5,6,7` (IBM: choose the physical qubits yourself).
`cliq FILE --backend hardware:ibm:ibm_fez` means the same as `cliq run FILE --device ibm:ibm_fez`.

### 19.6 Jobs

```bash
cliq job status ibm:cx2v...    # or: cliq job status last
cliq job wait last
cliq job results last --json
cliq job cancel last
cliq jobs                      # what you submitted from this computer
```

### 19.6b The same commands at the `cliq>` prompt

Open the circuit as usual (`cliq bell.cliq`) and type the hardware commands there. The circuit is
the one the prompt has loaded, so there is no file name to repeat:

```text
cliq> hardware                  what is set up, and a first run in order
cliq> login ionq                asks for the key and hides it as you type (ibm and braket ask for theirs)
cliq> devices ionq              the quantum computers you can use
cliq> device ionq:simulator     choose one ('device' alone shows it, 'device none' clears it)
cliq> preflight 1000            check the circuit for it; nothing is sent
cliq> run 1000 hardware         show the estimate, ask, then submit and wait
cliq> run 1000 on ibm:ibm_fez   the same with the device named in the command
cliq> job status last           also job results, job wait, job cancel, jobs
```

`estimate`, `stats`, `explain`, `tokens` and `doctor` are the same helper commands as in 19.1,
for the loaded circuit. Anything the command line accepts after the device works here too, for
example `run 1000 on ionq:qpu.forte-enterprise-1 --yes` or `run 1000 hardware --no-wait`. `run 1000`
without a device is still the simulator.

Two safety rules apply: the prompt asks before it submits exactly as `cliq run` does (and refuses
piped input unless you add `--yes`), and it will not submit if the file has changed since it was
loaded: type `recompile` first, so what you submit is what you are looking at.

### 19.7 What CLIQ changes in your circuit

Hardware does not run your gates as written. CLIQ does the translation itself, and checks it
against the simulator in its tests:

* Gates with controls, `SWAP`, `RXX`/`RYY`/`RZZ`, `ISWAP` and your own `MATRIX` gates become
  one-qubit gates and CNOTs; runs of one-qubit gates are merged.
* For IBM, the CNOTs become the chip's `cz`, the one-qubit gates become `rz`, `sx` and `x`, and
  the qubits are placed on the device's coupling map: CLIQ looks for a placement where every
  two-qubit gate lands on a coupled pair, and if there is none it inserts SWAPs (the report says
  how many). The router looks ahead at the gates to come,
  and on small chips searches for the fewest SWAPs; `--minimize depth` keeps the circuit shorter
  instead, and a CNOT next to a SWAP on the same pair is cancelled. It keeps your gates in their
  order, so a router that reorders them (Qiskit's transpiler, on an export from `--to-qasm`) can
  need fewer SWAPs on a deep circuit. IonQ and Braket accept any pair of qubits and compile for their device themselves.
* A circuit with no `MEASURE` has every qubit measured at the end, as a simulator's shots do.
* Bitstrings come back in CLIQ's order: qubit 0 is the leftmost character.

What is not supported yet: `if`/`while` blocks (classical feedback), measuring a qubit twice,
`NOISE` (a warning says it is not sent: real chips have their own), and `--expect` (compute it from
the counts). IonQ returns probabilities, not shots, so its counts are the probabilities times the
shots, and the output says so.

### 19.8 Trying it without spending much

* IonQ's cloud simulator is free: `cliq run bell.cliq --device ionq:simulator`.
* IBM's Open plan includes 10 free QPU minutes per 28 days; a small circuit takes seconds.
* Braket's on-demand simulator `sv1` costs a few thousandths of a dollar for a small circuit.
* Start with `--dry-run`, keep `--shots` small, and read the estimate before you answer `y`.

### 19.9 Chips and SWAPs: `CHIP`, `MAP` and `cliq map`

You need no hardware account for this. So far any qubit could take part in a gate with any other.
On most real chips it cannot: the chip has its own qubits, some pairs of them joined by **links**,
and a two-qubit gate works only across a link. If your two qubits are not linked, one has to move
first, by a **SWAP**, which exchanges the states of two linked qubits. SWAPs take time and add
noise on hardware, so fewer is better.

Say which chip with a `CHIP` line, and where each of your qubits starts with a `MAP` line.
`MAP 0->1` means "circuit qubit 0 sits on chip qubit 1". This is `docs/examples/32-chip.cliq`:

```cliq
CHIP line 4
MAP 0->1, 1->0, 2->2, 3->3
H [0]
X [0] [1]
X [0] [2]
X [0] [3]
```

```text
$ cliq map 32-chip.cliq
Chip: line 4 (4 qubits, 3 links)
Mapping (yours): q0 on 1, q1 on 0, q2 on 2, q3 on 3

  0:q1──1:q0──2:q2──3:q3

SWAPs: 1   Gates on 2+ qubits: 3   Depth: 4 -> 5
  line 8: CX q0, q3 needs SWAP 1<->2
Note: exact: no routing from your mapping needs fewer SWAPs with the gates in this order

MAP 0->1, 1->0, 2->2, 3->3
```

The picture shows `chip qubit:your qubit`. **Depth** is the number of time steps the circuit takes,
without and with the SWAPs. The last line is the `MAP` line to copy.

Try another placement without editing the file:

```text
$ cliq map 32-chip.cliq --map "0->0, 1->1, 2->2, 3->3"
Chip: line 4 (4 qubits, 3 links)
Mapping (yours): q0 on 0, q1 on 1, q2 on 2, q3 on 3

  0:q0──1:q1──2:q2──3:q3

SWAPs: 2   Gates on 2+ qubits: 3   Depth: 4 -> 6
  line 7: CX q0, q2 needs SWAP 0<->1
  line 8: CX q0, q3 needs SWAP 1<->2
Note: exact: no routing from your mapping needs fewer SWAPs with the gates in this order

MAP 0->0, 1->1, 2->2, 3->3
```

**How CLIQ routes.** For each gate on two qubits that are not linked, the router picks SWAPs that
also help the next gates. On a small chip (about 8 or 9 qubits, without `if`, `while` or `break`) it
also tries every routing, and then says `exact: ...`: no routing with your gates in this order needs
fewer SWAPs. Otherwise it says `found by looking ahead: ...`, and there may be a better one.

**Swaps or depth.** `--minimize swaps` (the default) keeps the number of SWAPs small.
`--minimize depth` keeps the number of time steps small: it is never deeper, but SWAPs that run side
by side are still SWAPs, and it can need many more of them, up to nearly twice as many. On hardware
every SWAP adds noise, so ask for depth only when time is what limits you. At the prompt this is
`map minimize depth` and `map minimize swaps`.

**Compare the routers** with `--compare`:

```text
$ cliq map 32-chip.cliq --map "0->3, 1->1, 2->0, 3->2" --compare
Chip: line 4 (4 qubits, 3 links)
Mapping (yours): q0 on 3, q1 on 1, q2 on 0, q3 on 2

  0:q2──1:q1──2:q3──3:q0

SWAPs: 2   Gates on 2+ qubits: 3   Depth: 4 -> 6
  line 6: CX q0, q1 needs SWAP 2<->3
  line 7: CX q0, q2 needs SWAP 0<->1

Router        SWAPs  Depth  Start (circuit qubit -> chip qubit)
walk              3      7  0->3, 1->1, 2->0, 3->2
look-ahead        2      6  0->3, 1->1, 2->0, 3->2  (used)
exact             2      6  0->3, 1->1, 2->0, 3->2  (used)
Note: exact: no routing from your mapping needs fewer SWAPs with the gates in this order

MAP 0->3, 1->1, 2->0, 3->2
```

`walk` is CLIQ's first router, which moved one qubit along the shortest path; it is kept only for
this comparison. `(used)` marks the rows that match what CLIQ does with your circuit. The `exact`
row is missing on big chips, with a note that says why. With `--json`, the rows are in `compare` and
`link_swaps` counts the SWAPs made on each link; the [playground](https://cliqlang.org/playground/)
draws those counts on the chip.

**The chips.** `cliq map --chips` lists them:

```text
$ cliq map --chips
  line N           N qubits in a row
  ring N           N qubits in a circle
  grid RxC         R rows of C qubits, joined to their neighbours
  star N           N qubits, all joined to qubit 0 only
  full N           N qubits, every pair joined (never needs a SWAP)
  links 0-1, 1-2   your own chip, one a-b pair per joined pair
  ibm_fez          156 qubits, Heron r2 (map bundled 2026-12-30)
  ibm_marrakesh    156 qubits, Heron r2 (map bundled 2026-12-30)
  ibm_kingston     156 qubits, Heron r2 (map bundled 2026-12-30)
  ibm_pittsburgh   156 qubits, Heron r3 (map bundled 2026-12-30)
  ibm_torino       133 qubits, Heron r1 (map bundled 2026-12-30)
  ibm_brisbane     127 qubits, Eagle r3 (map bundled 2026-12-30)
```

The IBM maps are copies with a date, taken from the fake backends Qiskit publishes (Apache 2.0).

**The rules.**

* Without `MAP`, CLIQ suggests one (`Mapping (suggested)`). A `MAP` may name only some qubits; CLIQ
  places the rest. The suggestion is not always the best possible on big chips.
* `DEFINE` names work in `MAP`, and `draw` shows them beside `q0`, `q1`.
* `CHIP` and `MAP` change no result (unless you add noise on the SWAPs or over time,
  below): the state and the counts are numbered by your qubits, as before. A file without `CHIP` behaves as it always did.
* SWAPs made inside an `if` or `while` block are undone at its end, so the mapping after the block
  is known.
* A wrong line stops with an error that names it, for example a chip too small or a chip qubit
  used twice.

**Noise on the SWAPs.** On a real chip every SWAP can go wrong. Two lines say how often:

* `NOISE SWAP = p`: after each SWAP the router adds, each of the two chip qubits gets a random
  Pauli error (X, Y or Z) with chance `p`.
* `NOISE LINK 1-2 = p`: the chance for SWAPs on the link between chip qubits 1 and 2, instead of
  the `NOISE SWAP` one (chip qubit numbers, not yours).

Now where the qubits start matters for the result, not only for the cost. This GHZ state should
measure `0000` or `1111`, and `X0 X1 X2 X3` should be 1:

```cliq
CHIP line 4
NOISE SWAP = 0.05
H [0]
X [0] [1]
X [0] [2]
X [0] [3]
```

With the qubits in order it needs 2 SWAPs; with `0->1, 1->0` only 1:

```text
$ cliq noisy.cliq --expect "X0 X1 X2 X3" --density --map "0->0, 1->1, 2->2, 3->3"
<X0 X1 X2 X3> = 0.758834564671
$ cliq noisy.cliq --expect "X0 X1 X2 X3" --density --map "0->1, 1->0, 2->2, 3->3"
<X0 X1 X2 X3> = 0.871111109257
```

The chance of reading `0000` or `1111` goes from 87% to 93%. `cliq map` shows the rate of each
link it uses and the chance that no SWAP goes wrong (here 81.5% and 90.2%); a block of `if` or
`while` is counted once there.

* Both lines need a `CHIP` line (or `--chip`), and without them nothing changes. With them,
  `--chip`, `--map` and `--minimize` also work with `--json`, `--expect` and `--density`.
* `NOISE T1`, `T2` and `IDLE` ([chapter 13](#noise-that-takes-time-t1-and-t2)) change results on a
  chip too, even without the two lines above: a SWAP takes time (three times the `CNOT` time of
  its two qubits), so the other qubits age while they wait. Then `--chip` and `--map` work with
  `--json` and `--expect`. Here qubit 0 holds a 1:

  ```cliq
  # A 1 on qubit 0 waits while a routed CNOT is under way
  CHIP line 3
  NOISE T1 = 100us
  NOISE TIME 2Q = 1us
  X [0]
  X [0] [2]
  ```

  ```text
  $ cliq wait.cliq --density --expect Z0
  <Z0> = -0.979466136975
  $ cliq wait.cliq --density --expect Z0 --map "0->0,1->1,2->2"
  <Z0> = -0.921578878305
  ```

  With no `MAP`, CLIQ puts the two qubits side by side and no SWAP is needed. The second run
  forces them apart, and the one SWAP lets the 1 fade more (`-1` would be a perfect 1).
* Only the router's SWAPs are hit, not a `SWAP` you wrote. Your other `NOISE` lines act on your
  gates, as before, and not on the router's SWAPs.
* Shots, the prompt's `f` and `b`, `--density` and the stabilizer and MPS backends include the
  errors; nothing is sent to real hardware.
* The router does not look at the rates: it keeps the SWAPs (or depth) small as before. Choose a
  `MAP` to stay off a bad link.

**At the prompt**, `map` shows the picture and cost, `map minimize depth` changes what the router keeps small, `map 0 3` moves circuit qubit 0 to chip qubit
3 (exchanging if another qubit is there), `map auto` takes CLIQ's suggestion, and `map save` writes
or replaces the `MAP` line in your file and touches nothing else. Moving a qubit changes the steps,
so the circuit goes back to its start. `draw`, `f` and `b` show each SWAP as a step of its own:

```text
$ cliq 32-chip.cliq
cliq> draw
Circuit: 4 qubits, 5 steps (none applied yet, dotted)

       1    2    3   4 swap 1-2 5
q0 ┄┄┄┤H├┄┄┄●┄┄┄┄●┄┄┄⇄┄┄┄┄┄┄┄┄┄┄●┄┄┄┄
            │    │              │
q1 ┄┄┄┄┄┄┄┄┄⊕┄┄┄┄┼┄┄┄┄┄┄┄┄┄┄┄┄┄┄┼┄┄┄┄
                 │              │
q2 ┄┄┄┄┄┄┄┄┄┄┄┄┄┄⊕┄┄┄⇄┄┄┄┄┄┄┄┄┄┄┼┄┄┄┄
                                │
q3 ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄⊕┄┄┄┄

Legend: ● control   ⊕ NOT target   ⇄ routing SWAP (numbers: chip qubits)   ┄ not applied yet
```

**For other tools.** `cliq map FILE --json` prints the mapping for programs. `--to-qasm --mapped`
writes OpenQASM on the chip's qubits, SWAPs included. `--chip` and `--map` do the job of the two
lines for any file, which is how you use this with OpenQASM:

```text
$ cliq 32-chip.cliq --to-qasm --mapped
Warning: qubits are the chip's (line 4, starting from MAP 0->1, 1->0, 2->2, 3->3); bits stay numbered by circuit qubit
OPENQASM 3.0;
include "stdgates.inc";
qubit[4] q;
h q[1];
cx q[1], q[0];
cx q[2], q[1];
cx q[1], q[2];
cx q[2], q[3];
```

There is no `swap` line: the SWAP is three CNOTs, one of which cancels the CNOT before it on the
same pair.

**Chip files.** A chip can come from a file. In a circuit write `CHIP file NAME`, where `NAME` is
looked up beside the circuit (a relative path, without `..`); on the command line give the path
to `--chip` (a value ending in `.json` or `.txt`, or with a `/` in it, is a file). CLIQ reads:

* plain text pairs, `0-1, 1-2`, separated by commas or new lines, with `#` comments;
* JSON: a list of pairs, a Qiskit backend configuration (`coupling_map`, `n_qubits`), a pytket
  `Architecture.to_dict()` with one index per node, or Amazon Braket device properties.

The device's qubit numbers are kept, a link works in both directions, error rates in the file are
ignored, and a file may be up to 16 MB and 1024 qubits. `docs/examples/33-lab.txt` is a line of
five qubits, and `docs/examples/33-chip-file.cliq` uses it:

```text
$ cliq map 33-chip-file.cliq
Chip: file 33-lab.txt (5 qubits, 4 links)
Mapping (suggested): q0 on 1, q1 on 0, q2 on 2

  0:q1     joined to 1:q0
  1:q0     joined to 0:q1, 2:q2
  2:q2     joined to 1:q0, 3:·
  3:·      joined to 2:q2, 4:·
  4:·      joined to 3:·

SWAPs: 0   Gates on 2+ qubits: 2   Depth: 3 -> 3

MAP 0->1, 1->0, 2->2
```

The same chip can be typed as `--chip "links 0-1, 1-2"`, or as `--chip "device 10-11, 11-12, 3"`
for a device with its own numbers: `a-b` is a link, a number alone is a qubit with no link, and
a number that is not written is no qubit.

**Layouts from other tools.** `--map` also takes a `.json` file holding a list, as Qiskit's
`initial_index_layout()` gives it (entry i is the chip qubit of circuit qubit i), or an object
`{"0": 3}`. `--save-layout out.json` writes the start mapping CLIQ used as such a list, ready to
be Qiskit's `initial_layout`; it never overwrites the circuit or the chip file.

```text
$ cliq map 33-chip-file.cliq --save-layout layout.json
```

**A circuit that is already routed.** `cliq map FILE --routed --chip CHIP` takes the file's qubit
numbers as the chip's (for example OpenQASM that Qiskit transpiled), moves nothing, and reports
its gates on two or more qubits, `SWAP` gates and depth, and every gate on qubits the chip does
not join. It ends with exit code 1 if there is any, so a script can check it. Save this as
`routed.qasm`:

```qasm
OPENQASM 3.0;
include "stdgates.inc";
bit[2] c;
h $0;
cx $0, $1;
cx $0, $2;
c[0] = measure $0;
c[1] = measure $2;
```

```text
$ cliq map routed.qasm --routed --chip "line 3"
Chip: line 3 (3 qubits)
Qubits used: 3
Gates on 2+ qubits: 2   SWAP gates: 0   Depth: 4
1 gate on qubits that are not joined:
  line 6: cx on 0, 2
(exit code 1)
```

Add `--json` for the same as data: `chip`, `chip_qubits`, `qubits_used`, `two_qubit_gates`,
`swaps`, `depth`, `off_link` (`line`, `gate`, `qubits`) and `ok`.

The [guide book's chapter 12](../book/12-chips.md) has four "fewest SWAPs" puzzles.

---

## 20. Tips, tricks and things to know

* **Same luck every time: `CLIQ_SEED`.** Measurements and noise use random number generators. Set the
  environment variable `CLIQ_SEED` to any whole number to make the luck repeatable:
  `CLIQ_SEED=42 cliq file.cliq`. Without it, each run gets fresh luck. A few tables of
  `run <shots>` stay the same even then (chapter 6), and so does the noise of the prompt
  (chapter 13).
* **Drawing width.** `draw` wraps long circuits to the width of your terminal (100 characters
  when it cannot tell). `draw 60`, `CLIQ_DRAW_WIDTH=60` or `COLUMNS=60` choose another width.
* **Plain or coloured drawings.** `draw` uses colour only in a terminal. `NO_COLOR=1` or
  `CLIQ_COLOR=never` turn it off, `CLIQ_COLOR=always` keeps it on even in a file.
* **`draw` shows everything.** Steps that have not run yet are drawn on a dotted wire `┄`.
* **The amplitudes show about 4 digits.** CLIQ keeps the state in double precision (about 16
  digits) and prints 4 of them. `--json` (chapter 17) prints every digit.
* **Big circuits.** Up to 24 qubits are simulated in the prompt and with the default simulator (wider
  ones are only drawn and mapped, chapter 6). Each extra
  qubit doubles the memory and time. From 20 qubits up, `backward` cannot undo steps, because
  saving the states would use too much memory. Below that it goes back as many steps as fit in
  1 GB: 128 at 19 qubits, 1,024 at 16. Special circuits can be far bigger: Clifford
  circuits with `--backend stabilizer`, barely entangled ones with `--backend mps` (17.5).
* **Speed.** `CLIQ_THREADS`, `CLIQ_FUSION` and `CLIQ_NO_SIMD` tune the simulator (17.6).
* **Windows line endings and odd characters.** Files saved on Windows work fine. Letters that
  are not plain English (like `é`) are only allowed in comments.
* **Leaving a loop early.** Use `break` and `continue` inside an `if` (chapter 9.3).
* **Where the rules come from.** Every design choice in CLIQ is written down, with reasons, in
  `my-maven-project/rust/DECISIONS.md` (the "ADR" entries).
* **Say thanks.** CLIQ is free. The coffee behind it is not. If this guide helped, you can
  [support me on PayPal](https://paypal.me/Abdoman77). Not supporting me is also a valid state,
  and every command keeps working.

---

## 21. Cheat sheet

```cliq
# ---------- comments ----------
# anything after a # is ignored

# ---------- gates ----------
H [0]                 # one list: targets only
X [0,1]               # X on qubit 0 and on qubit 1
X [0] [1]             # controlled NOT: control 0, target 1
X [0,1] [2]           # Toffoli: two controls
SWAP [] [2,3]         # needs exactly two targets
Y [2]
Z [1]
S [3]
T [3]
Sdg [3]               # also Tdg, SX, SXdg
I [0]                 # also U [0] and V [0]
ISWAP [] [0,1]        # two-qubit gates need exactly two targets
H [range(4)]          # qubits 0,1,2,3
H [range(2,5)]        # qubits 2,3,4

# ---------- rotations (radians) ----------
Rx(pi/2) [0]
Ry(pi/4) [1]
Rz(-pi/8) [2]
Ph(pi) [3]
RPh(pi/4) [0] [1]     # rotations can have controls too
P(pi/4) [0] [1]       # = U1(pi/4); a controlled P is OpenQASM's cp
U3(pi/2, 0, pi) [2]   # = U(..); also U2(phi, lambda)
RZZ(pi/3) [] [0,1]    # also RXX, RYY

# ---------- measuring and decisions ----------
MEASURE [0,1]
if [0] == 1 and [1] != 0:
    X [2]
endif                 # or: end
while [0] == 0:       # stops after 10,000 rounds at most
    H [0]
    MEASURE [0]
endwhile              # or: end

# ---------- loops ----------
for [3]:              # repeat 3 times
    H [0]
endfor                # or: end
for q [range(0,6,2)]: # q = 0, 2, 4
    X [q] [q+1]
endfor
for q [1,3]:          # q = 1, 3
    H [q]
endfor
for i [range(4)]:
    MEASURE [i]
    if [i] == 1:
        break         # leave the loop (continue: skip to the next round)
    end
endfor

# ---------- names and recipes ----------
DEFINE THETA = pi/4
MACRO BELL [a, b]:
    H [a]
    X [a] [b]
end                   # or: endmacro
BELL [0, 1]
BELL [b=3, a=2]
for i [range(1,4)]:
    BELL [i-1, i]     # maths is fine in a call
endfor
WITH a=0, b=1:
    X [a] [b]
end                   # or: endwith

# ---------- custom gates and oracles ----------
MATRIX: MyGate = [0 1, 1 0]
MyGate [0]
ORACLE [0,1] [2] [3]          # flip qubit 2 when qubits 0,1 hold 3 (binary 11)
ORACLE [0,1] [2] b[01,10]
ORACLE [range(0,3)] [3] [5]   # inputs as a range
```

```cliq
# ---------- chip and placement (change a result only with NOISE SWAP, LINK, T1, T2 or IDLE) ----------
# CHIP line 5        # or ring 6, grid 2x3, star 5, full 4, links 0-1, 1-2, ibm_torino, file lab.txt
# MAP 0->2, 1->0     # circuit qubit 0 sits on chip qubit 2

# ---------- noise (put at the top of a circuit) ----------
NOISE BITFLIP = 0.01
NOISE PHASEFLIP = 0.01
NOISE DEP = 0.01
NOISE FID = 0.995
NOISE DAMP = 0.01
NOISE MEAS_ERROR = 0.01       # reading mistakes
NOISE DEP CNOT = 0.02         # one gate only
NOISE DEP [0] = 0.03          # one qubit only, or a list: [0,1]
NOISE DEP CNOT [1] = 0.05     # both; the more exact line wins
NOISE {                       # the same entries, one per line
    PHASEFLIP [1] = 0.02
}
# NOISE FROM "device.noise"   # the rates of a file
# NOISE FROM ibm_fez          # the errors of a real IBM chip (then: cliq noise FILE)
NOISE T1 = 100us              # also T2; ns, us or ms; [0] for one qubit
NOISE TIME 2Q = 68ns          # gate times: 1Q, 2Q, 3Q, MEAS or a gate
NOISE IDLE = 0.001            # each layer a qubit waits
NOISE DEP2 CNOT = 0.01        # one joint error on both qubits
NOISE MEAS_ERROR [0] = 0.02 0.05   # 0 read as 1, then 1 read as 0
# KRAUS: NAME = [1 0 0 0.9] [0 0.4358898943540674 0 0]
# NOISE CHANNEL NAME X = 1    # your own channel, on every X
# NOISE SWAP = 0.02           # on the router's SWAPs (needs CHIP)
# NOISE LINK 0-1 = 0.05       # one link of the chip

# ---------- VQE (run with --vqe) ----------
Ry(@) [0]
Rz(2*@+0.5) [1]
```

**Prompt commands:** `f` `b` `state` `r` `run` `run <shots>` `frun` `rrun` `show <qubits>`
`expect <observable>` `mitigate <how> <observable>` `draw` `map` `recompile` `help` `exit`

**Command line:** `cliq <file.cliq> [--vqe]`, with `CLIQ_SEED=<number>` for repeatable luck.
`cliq file.qasm` opens OpenQASM; `--to-qasm`, `--to-qasm2` and `--to-cliq` convert;
`--json [--shots N] [--seed N] [--bit-order q0-left|q0-right] [--qubits LIST] [--memory] [--no-state]` prints
results for other programs; `--expect "Z0 Z1 + 0.5*X0"` prints expectation values;
`--density` evolves the density matrix (exact noise, up to 13 qubits);
`--noise FILE` adds a noise file's rates; `--legacy-seed` draws a noisy run's seed as CLIQ 2.6.0 did;
`--backend stabilizer|mps [--bond-dim N] [--cutoff X]` runs Clifford or barely entangled circuits of any size,
with `NOISE` too (`--approximate`: relaxation as Pauli errors on the stabilizer backend);
`--expect OBS --mitigate readout|zne|readout,zne [--shots N]` takes noise back out of a value;
`--vqe [--optimizer bfgs|lbfgs|cobyla|spsa] [--init zero]` tunes `@` angles.
Other commands: `cliq ansatz uccsd|qaoa`, `cliq hamiltonian --openfermion FILE|--maxcut EDGES`,
`cliq check FILE` (guide book exercises), `cliq lsp` (editor server).
Chips (19.9): `cliq map FILE [--chip SHAPE] [--map PAIRS] [--minimize swaps|depth] [--compare] [--save-layout out.json] [--json]`,
`cliq map FILE --routed --chip CHIP [--json]`, `cliq map --chips`,
`cliq FILE --to-qasm --mapped`. `--chip` also takes a chip file, `--map` a `.json` layout.
Pictures: `cliq draw FILE [width]`.
Hardware (chapter 19): `cliq run FILE --device ibm:ibm_fez|ionq:qpu.forte-1|braket:sv1 [--dry-run]
[--shots N] [--yes]`, `cliq noise FILE [--noise F|ibm_fez] [--shots N] [--seed N] [--json]`, `cliq devices`, `cliq job status|results|wait|cancel ID`, `cliq jobs`,
`cliq login|logout`, and the helpers `cliq tokens|stats|estimate|explain FILE` and `cliq doctor`.
Environment: `CLIQ_SEED`, `CLIQ_THREADS`, `CLIQ_FUSION`, `CLIQ_NO_SIMD`, `CLIQ_COLOR`, `CLIQ_DRAW_WIDTH`.

**Release scripts (`release/`):** `build.sh` / `build.bat` (build), `cliq-run` /
`cliq-run.bat` (run without installing), `setup.sh` / `setup.bat` (install).
