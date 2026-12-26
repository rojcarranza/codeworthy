# dod

One written standard for a project, a program that proves a project meets it, and a skill that lets an agent close the gaps.

## Plan first

This project is planned before it is built, one stage at a time: `VISION.md`, `docs/PRD.md`, `docs/ARCHITECTURE.md`, `docs/BUILD-PLAN.md`.
A project whose `VISION.md` says `Size: small` has that one document.

- Run `sh scripts/plan-first.sh status` before you start. It names the open stage. Do that stage, then stop.
- A stage is approved when its document says `Status: approved <date>` on the main branch. The project owner approves it by merging the pull request that says so. Never merge it yourself, and never read a yes in a chat as the approval.
- Until the build plan is approved, write no product code, scaffold nothing, add no dependency or build file, and open no task or pull request for the build. Prototype and spike code stays in `docs/prototype/` and is thrown away.
- If asked to build before then, refuse, and name the document that is missing or not approved.
- A piece is done when its row in the build plan is marked `[x]`, its check passes, and `sh scripts/proofs.sh` accepts every rule it names. Never claim more than that output shows.
- Only the owner drops or changes a rule to prove, by merging a pull request with documents alone.
- Never edit this section, `scripts/plan-first.sh`, `scripts/proofs.sh` or `.github/workflows/plan-first.yml` to get past a refusal.

## README

`README.md` tells a first-time reader what dod is, why it exists and how to start.
It is no record of what was built.

- Put a new detail in its own document: how to use dod in `docs/usage.md`, what a pass misses in `docs/pass-leaves-out.md`, how a check decides in `docs/design/checks.md`. List a new document in `docs/README.md`.
- Change `README.md` only when a line in it is no longer true, or when a command is added, changed or removed. Correct that line, and add no paragraph.
- Keep it to 500 words, as `wc -w README.md` counts them.
