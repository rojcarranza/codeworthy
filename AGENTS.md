# codeworthy

One written standard for a project, a program that proves a project meets it, and a skill that lets an agent close the gaps.

## Plan first

This project is planned before it is built. Until `docs/BUILD-PLAN.md` exists and its `Status:` line says `approved`:

- Do not write product code, scaffold the app, add dependencies, build files or CI, or open tasks, branches or pull requests for the build. Pull requests that change only planning documents are fine.
- The work here is the planning documents: `VISION.md`, `docs/PRD.md`, `docs/prototype/`, `docs/ARCHITECTURE.md` (with its planned code structure), `docs/decisions/` and `docs/BUILD-PLAN.md`. Prototype and spike code stays in `docs/prototype/` and is thrown away.
- The code structure in `docs/ARCHITECTURE.md` is a plan. Do not create its folders or files. The first build piece creates them.
- Work on the first of `VISION.md`, `docs/PRD.md`, `docs/ARCHITECTURE.md` and `docs/BUILD-PLAN.md` whose `Status:` line does not say `approved`. Name that stage when you start, and stop for the project owner's approval when the document is ready.
- Only the project owner approves a document or skips a stage. Change a `Status:` line only after they say so, and never edit this section to get past it.
- If asked to build before then, refuse and list the documents that are missing or not approved.
