# What a pass leaves out

A pass from dod says that the rules it checked were met.
It does not say the project is safe to ship.
Every report links here (RPT-9).

dod is still being built, so most rules are not checked yet.
Each report lists them under "not checked", and leaves them out of the verdict and the score.

## What dod trusts

| Trusted | What for |
|---|---|
| Git | Which files are tracked, and the checked-out commit |
| rustfmt and rustc on the search path | The format of Rust files, when their release is the pinned one |
| The computer dod runs on | That the tools are what they say they are |

This version asks nothing of any host.

dod reads the files as they are in the working copy.
A report that says "with uncommitted changes" judged something other than the commit it names.

## Rules dod does not check

| Rule | Built in piece |
|---|---|
| Rule file | 7 |
| Tests run | 8, 9, 17, 18 |
| Honest tests | 10 |
| Fixes bring tests | 10 |
| Coverage | 11, 12 |
| Format, for Shell | 5 |
| Lint | 4, 5 |
| Types | 4 |
| Files | 6 |
| Secrets | 6 |
| Proven merge | 13, 16 |
| Exceptions | 10 |
| What was asked for | 14 |
| Release | 15 |
| Documents, dependencies, workflow files, agent guard | After the first version |

The pieces are those of the [build plan](BUILD-PLAN.md).

## Rules for agents

No program checks these, and they are no part of the verdict:

- a failing test comes before the code;
- evidence comes before a claim;
- the cause comes before a fix;
- a lesson becomes a lint step or a test before a written rule;
- secrets live in a named store, never in the project;
- a project that needs crash reports has them.

## Code dod does not judge

- A language dod cannot judge is named in the report with its share of the code. The verdict can still read done, for the languages checked.
- A language dod does not know by its extension or its `#!` line is not counted at all.
- A submodule's files are not read.

## What a covered line does not prove

dod does not check coverage yet.
When it does, a covered line will mean that a test ran it, and not that a test would fail if the line were wrong.

## Wrong passes dod does not refuse yet

| Rule | What passes |
|---|---|
| Format | Code under `#[rustfmt::skip]` |
| Format | Code in a file that `include!` reads and whose name does not end in `.rs` |
| Format | A project's own `rustfmt.toml` that loosens the style, such as a very wide line |
