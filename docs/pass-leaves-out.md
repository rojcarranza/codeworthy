# What a pass leaves out

A pass from dod says that the rules it checked were met.
It does not say the project is safe to ship.
Every report links here (RPT-9).

dod is still being built, so most rules are not checked yet.
Each report lists them under "not checked", and leaves them out of the verdict and the score.

## What dod trusts

| Trusted | What for |
|---|---|
| Git | Which files are tracked, the checked-out commit, and which commits it holds |
| rustfmt, clippy, cargo and rustc on the search path | The format, lint and types of Rust files, when their release is the pinned one |
| A project's own programs | That they do no harm when `dod release` builds them and runs each with `--version` |
| shfmt and shellcheck on the search path | The format and lint of Shell files, and the lines of a Shell function, when their release is the pinned one |
| GitHub, and `curl` on the search path | Which branch is main, which commit is its newest, what the merge rule asks, and which release of dod is the newest |
| The registries a project's packages come from | That a package is what the project means it to be |
| The computer dod runs on | That the tools are what they say they are, and that nothing outside the project changes them, such as cargo's configuration in the home folder |

dod asks GitHub about the project that the remote `origin` names. In a fork, that is the fork and its own main.
Cargo fetches the packages that a project names and the computer does not hold.
Building a change runs its build scripts and macros, with all that the person who runs dod may do.
dod does not hand them `GH_TOKEN` or `GITHUB_TOKEN`, but such code can still look for a token on the computer. So give dod one that can only read.
Without a tracked `Cargo.lock`, cargo picks their versions anew, so two runs of one commit may differ.

dod reads the files as they are in the working copy.
A report that says "with uncommitted changes" judged something other than the commit it names.

## Rules dod does not check

| Rule | Built in piece |
|---|---|
| Tests run | 8, 9, 17, 18 |
| Honest tests | 10 |
| Fixes bring tests | 10 |
| Coverage | 11, 12 |
| Files | 6 |
| Secrets | 6 |
| Proven merge, for a job that was skipped or never ran | 16 |
| Exceptions | 10 |
| What was asked for | 14 |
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
- A language dod does not know by its extension or its `#!` line is not counted at all. That covers a file of Shell code with neither, which other scripts read.
- A submodule's files are not read.

## What a covered line does not prove

dod does not check coverage yet.
When it does, a covered line will mean that a test ran it, and not that a test would fail if the line were wrong.

## Wrong passes dod does not refuse yet

| Rule | What passes |
|---|---|
| Rule file | A project with no rule file, or with a missing or changed block. Both are only listed |
| Rule file | A setup or single-file command that does not work, since dod only looks for its line |
| Rule file | A path that is gone, where it stands in plain text or in fenced code. It is not listed |
| Format | Code under `#[rustfmt::skip]` |
| Format | Code in a file that `include!` reads and whose name does not end in `.rs` |
| Format | A `rustfmt.toml` on main that loosens the style, such as a very wide line. It is listed |
| Lint | A finding under an `#[allow]` in the source, until piece 10 |
| Lint | A lint that main's own settings turned off before. It is listed |
| Lint | A finding under a `# shellcheck disable` in a script, until piece 10 |
| Lint | A long run of Shell code outside any function, since only functions are measured |
| Lint | A Shell function kept short by joining its commands with `&&` or `|` on one line, which shfmt leaves as it is |
| Lint | A longer version of a function that was over 100 lines on main. It is listed |
| Lint, types | Code behind a feature that is off, or behind a `cfg` for another system |
| Lint, types | A Rust file that no build reads. It is listed |
| Lint, types | A build script or a macro that changes the files or the tools while they run |
| Proven merge | A required check on GitHub that does not run dod. The report names the checks a merge needs, and piece 16 gives the gate's check its name |
| Proven merge | A merge rule that some people may bypass, since GitHub shows that only to who may change it |
| Proven merge | A main that moves on after dod asked. Only GitHub's own merge rule can hold that back |
| Types | An error that shows only when the program is linked |
| Release | A changelog entry, notes or a way to roll back of empty words, since dod only sees that text stands there |
| Release | A project's first version, where main has none. `dod release` judges its tag |
| Release | A version kept in another place than `Cargo.toml` or `VERSION` |
| Release | A version raised in a folder below, while a file at the root gives the project's. `dod release` lists that program |
| Release | A version released before, in a copy that did not fetch the tags. It is listed when the copy has no tag at all |
| Release | A Shell program, or one behind a feature that is off, that prints another version. `dod release` lists both |
