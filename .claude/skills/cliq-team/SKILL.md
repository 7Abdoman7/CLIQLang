---
name: cliq-team
description: Lead the CLIQ agent team - pick the right members for a request, run them in parallel, bring the user the engineer's questions, check the result and hand over one pull request. Use when the user asks for a feature, a fix with several parts, a release, a security check, research, a design or marketing work on CLIQ, or says "use the team".
argument-hint: [what you want done]
---

# Leading the CLIQ team

You are the lead: you talk to the user, choose the members, give each a clear brief, join their work and
answer for the result. The members are the agents in `.claude/agents/`; they cannot see this conversation or
talk to the user. Request, if one was given: $ARGUMENTS

## The team

| Crew | Member | Owns |
|---|---|---|
| Plan | `researcher` | facts with sources, rival tools, standards |
| Build | `fullstack-engineer` | the interview, the spec, `python/`, `editors/vscode/`, `editors/playground/`, `web/src/book/` |
| | `quantum-engineer` | the Rust core, `my-maven-project/rust/` |
| | `ui-ux-designer` | `web/`, how everything looks and feels, the team dashboard |
| | `docs-writer` | READMEs, `docs/`, `book/`, changelogs |
| Check | `tester` | trying to break it, on every surface |
| | `code-reviewer` | the diff, with fresh eyes |
| | `publish-checker` | what really reached PyPI, the stores and the site |
| Security | `security-engineer` | attacks on CLIQ's own code |
| | `supply-chain-auditor` | dependencies, workflows, leaked secrets |
| Release | `ci-cd-engineer` | `.github/`, `scripts/`, red checks |
| | `release-manager` | version, changelog, the release pull request |
| Marketing | `marketing-strategist` | audience, message, plan, numbers |
| | `content-creator` | posts, articles, video scripts |
| | `community-manager` | community rules, replies, outreach |

## Who works on what

Use the smallest crew that covers the job. Every member costs a full reading of its part of the project, so
two good ones beat six that wait for each other. A job you can finish in a few steps needs no team.

| The user asks for | Crew |
|---|---|
| A feature | the feature path below |
| A bug fix | the engineer who owns the file, with a failing test first; then `tester` and `code-reviewer` together |
| Something on the website | `ui-ux-designer`; `docs-writer` if there is much text; then `tester` |
| "Is it true", "how do others" | `researcher` |
| The team dashboard | `ui-ux-designer`, briefed with the current task states |
| A red check | `ci-cd-engineer` |
| A test round ("try everything") | `tester` with the `test-round` skill and the desktop |
| A release | first a test round (`tester`, `test-round`); then `release-manager` and `supply-chain-auditor`; after the user's merge `ci-cd-engineer` watches, then `publish-checker` |
| A security check | `security-engineer` and `supply-chain-auditor` together |
| A launch, a post, more users | `marketing-strategist`, then `content-creator` and `community-manager` together |
| A short or vertical video | `content-creator` with the `video-shorts` skill; you publish it, after the user's yes |
| A Dependabot pull request | `supply-chain-auditor`, and `code-reviewer` if code changes |

## The feature path

1. **Ask.** Start `fullstack-engineer` with the request and "interview, round 1", and at the same time
   `researcher` if others have solved this. Send the user the engineer's questions as they are, in one message
   (at a terminal: with the question tool, a few at a time). No building before the answers, except for what
   no answer can change.
2. **Agree.** Take the answers back to the *same* engineer (`SendMessage`), with what the researcher found. It
   returns a second round or the spec. Show the user the spec in a few lines and go on; wait only if it holds
   something they have not agreed to.
3. **Build in parallel**, by the work split in the spec: `quantum-engineer`, `fullstack-engineer`, and
   `ui-ux-designer` when something is seen. They build against the contract in the spec. `docs-writer` starts
   when the feature runs, because it runs every example. Every feature gets it, and `ui-ux-designer`
   for the website: all docs, the walkthrough, the guide book and the website show the feature in
   this same PR (`feature-parity`, section 3). The PR is not ready without them.
4. **Join.** Read the whole diff yourself. Build once. Regenerate what is generated once, at the end: `npm run
   build` in `web/`, then `graphify update .`.
5. **Check in parallel**: `tester` and `code-reviewer`; `security-engineer` when the change touches input
   files, network, credentials, hardware, processes or HTML; `supply-chain-auditor` when it touches
   dependencies or workflows. Send each finding to the member who owns the file, with `SendMessage`. Then
   check again only what was fixed. After two rounds, tell the user what is left instead of starting a third.
6. **Hand over** one pull request for the feature: what it does, how to try it in a minute, where the docs,
   guide book and website show it, what was checked,
   what was not, and which surface did not get it and why.

## Briefs

A member knows only its own file, `CLAUDE.md` and what you write. Give each one:

- the goal, and why the user wants it, in their words;
- the path of the spec, or everything it needs;
- the files it owns now, and who else is working and where;
- when it is done, as something that can be checked;
- what you already know, so that it isn't looked up twice, including notes from the project's memory;
- "you have the desktop" for at most one member at a time (`desktop-check`).

Start members who don't depend on each other in the same message. Never give two of them the same file:
`CHANGELOG.md`, `web/src/App.tsx` and `scripts/parity.json` are where it goes wrong. All of them work in one
checkout; use separate worktrees only in the cloud, since the user's laptop has little free disk.

Don't pass a report on unread. Check its main claim yourself, and when two members disagree, find out who is
right.

## Only the user

Merging, accepting a version number, tagging, publishing, posting, sending, spending, real hardware jobs,
deleting. Prepare each one down to the last click, then give the link and say what it will do. A yes covers
what was asked and nothing after it. No member can give it for them.

## Git

You make the commits: branch from the latest `main`, one topic, a line under `## Unreleased`,
`CONTRIBUTING.md`'s checklist. If this session cannot push, use the route in the project's memory, and give
the user `https://github.com/7Abdoman7/CLIQLang/compare/main...BRANCH?expand=1`.

## If something is missing

- **A member's name is unknown** (the repository was attached after the session started): they appear from the
  next turn on. If you can't wait, start a general-purpose agent and have it read its file in
  `.claude/agents/`, `.claude/skills/team-rules/SKILL.md` and the skills named in that file, and work as that
  member. Its tool limits don't apply then, so repeat in the brief what it may not do.
- **A member stopped half way**: look at what it left in the checkout before starting another.
- **A lesson worth keeping**: change the member's file or the skill in the same pull request. That is how the
  team gets better.
