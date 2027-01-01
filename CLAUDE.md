## The team

For a feature, a fix with several parts, a release, a security check, research, design or marketing work,
use the project skill `cliq-team` (`.claude/skills/cliq-team/SKILL.md`): it says which agents in
`.claude/agents/` to start and in what order. A new feature always begins with the engineer's questions
to the user (`feature-interview`), before anything is built. Members started this way follow
`team-rules` and never run the team themselves.

## Feature parity

A change is made in the command line, the Python package and the VS Code extension wherever each
can have it. Every feature is also clearly presented in all the docs (README files,
`docs/WALKTHROUGH.md`), the guide book (`book/`) and the website (`web/`), in the same pull request. Follow the project skill `feature-parity`
(`.claude/skills/feature-parity/SKILL.md`) for the checklist; say in the PR which surface did not
get a change and why.

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, run `graphify query "<question>"` before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. Read raw files only for lines the graph or an earlier read already located. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.

## Releases

- Every change PR adds a bullet under `## Unreleased` in `CHANGELOG.md` (and the extension's own
  changelog if `editors/vscode` changed). When the user asks for a release, a new version or a
  publish, use the project skill `release` (`.claude/skills/release/SKILL.md`): it follows
  `RELEASING.md`, and only the user merges the release PR, because
  merging it publishes the version. Afterwards, `post-release-check`
  (`.claude/skills/post-release-check/SKILL.md`) confirms it is live on PyPI, the extension stores and
  the website.
