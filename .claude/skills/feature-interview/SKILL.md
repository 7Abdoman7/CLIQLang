---
name: feature-interview
description: Interview the user about a new CLIQ feature before anything is built, then turn the answers into a short spec the whole team builds from. Use at the start of every new feature, command, option, gate or page, and when a request can be read more than one way.
---

# The feature interview

The user wants to be asked a lot, so that the feature is worth the most it can be. The value is in the
questions they had not thought of, not in the number. The engineer writes the questions; the lead puts them to
the user and brings back the answers.

## Before the first question

Look for the answers yourself: the code (`graphify query`), `README.md`, `docs/WALKTHROUGH.md`,
`my-maven-project/rust/DECISIONS.md`, `cliq --help`, and by running the current program on a small circuit.
Anything found there is a fact to state, not a question to ask.

## Round 1: 8 to 15 questions

Start with **"What I checked"**: up to five facts that shape the feature, such as what CLIQ does today and
where it would clash. Then **"My defaults"**: up to five choices with one sensible answer, which the user only
has to read. Then the questions, numbered straight through and grouped, the ones that change the most first.

Each question:

- can be answered in a few words, and has two to four options with letters. Your pick comes first, marked "(my
  pick)", with the reason in a few words;
- shows the real thing when it is about something typed or seen: the exact line, the exact output;
- changes what gets built. If every answer leads to the same code, drop it; if one answer is clearly right,
  make it a default.

Go through these areas and skip what does not apply:

| Area | What to find out |
|---|---|
| Purpose | Who needs it, what they do today without it, what they can do after |
| Look and feel | The exact command, syntax or button, and what comes back |
| Edges | After a `MEASURE`; inside `IF`, `WHILE`, `for`, a macro; with `NOISE`; in VQE mode; with `--backend stabilizer` or `mps`; from 20 qubits up; with an OpenQASM file |
| Mistakes | What a beginner will type wrong, and what CLIQ should say |
| Output | Terminal, `--json`, or both; may a script rely on it |
| Surfaces | Command line, `cliq>` prompt, Python, VS Code, playground: which first, which never |
| Old behaviour | Does anything people use today change; is that acceptable |
| Speed | The size of circuit it must stay quick for |
| Safety | Files, network, credentials, real hardware, money |
| Learning | A guide book lesson or exercise; a walkthrough chapter |
| Show | What on the website or in a post would make someone try it |
| Scope | The smallest version worth shipping, and what waits |
| Proof | The one demo that shows it works |

Always include one question that challenges the request (a simpler or stronger version of it) and one that
offers two or three additions which would raise its value, each with its cost.

A mock-up of output that doesn't exist yet is called a mock-up. After the questions, add a part for the lead
only: what you ran to check the facts, and what you could not check.

End the questions with: *Answer like `1a 4c`, in your own words, or say "your picks" for the rest.*

## Round 2

Only what the answers opened up, usually 3 to 6 questions. "Your picks" is an answer: use them and don't ask
again. Stop when two engineers would build the same thing from what is written down. A third round needs a
reason.

## The spec

One page, in the user's words where they gave them:

1. **What it does**, in two sentences, and the demo that proves it.
2. **What people type and see**: exact lines and output for the normal case and the likely mistakes.
3. **The contract**: names and types of the Rust functions in `api.rs`, the Python functions, the JSON fields.
   Members build against this at the same time, so it must be exact.
4. **Decisions**: question, answer, who decided (user or your pick).
5. **Work split**: which member does what, in which files, and what depends on what.
6. **Tests**: what must be proven, on each surface.
7. **Not in this version.**

Save the questions, answers and spec outside the repository, where every member can read them: in a project
thread `/mnt/project-files/features/<name>/`, otherwise the session's scratch folder. A design decision worth
keeping goes in `DECISIONS.md` as an ADR.
