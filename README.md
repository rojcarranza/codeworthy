# dod

One written standard for a project, a program that proves a project meets it, and a skill that lets an agent close the gaps.

dod is being built, one piece of the [build plan](docs/BUILD-PLAN.md) at a time. There is no release yet.

So far `dod check` judges nine rules of a Git repository: its rule file, the format, lint and types of its tracked code, its files and secrets, whether the branch holds main's newest commit on GitHub, the parts of a release, and its test layers.
Rust is judged with rustfmt, clippy and `cargo check`. Shell is judged with shfmt, shellcheck and dod's own count of a function's lines, and has no types.
Files and secrets cover every tracked file: a code file over 1,000 lines, a built binary or a secret refuses.
It judges the change beside main: what main has too is listed, and what is new refuses. [The checks](docs/design/checks.md#format-lint-types-and-files) say how main's settings count.
A pass therefore says little: read [what a pass leaves out](docs/pass-leaves-out.md).
Every project pins an exact release of [betterleaks](https://github.com/betterleaks/betterleaks), the secret scanner, in a tracked file, such as `betterleaks = "2.0.3"` under `[tools]` in `mise.toml`.
One with Rust files pins an exact Rust release too, such as `channel = "1.97.0"` in `rust-toolchain.toml`; [the checks](docs/design/checks.md#pins) say which files count.
One with Shell scripts pins shfmt and shellcheck, such as by `shfmt = "3.15.0"` and `shellcheck = "0.12.0"` under `[tools]` in `mise.toml`.
Without a pin, or with tools of another release, the checks read as not run and dod refuses.
A change that raises the version in `Cargo.toml` or `VERSION` is a release: it needs a changelog entry, release notes and a way to roll back, as [the checks](docs/design/checks.md#release) say.
dod asks GitHub with `curl`, for the project that the remote `origin` names there. With no network, proven merge reads as not run and dod refuses.
A public project needs no sign-in. For a private one, or past GitHub's limit of 60 requests an hour, set `GH_TOKEN` or `GITHUB_TOKEN` to a token that can only read.
A merge rule on GitHub that is missing or weak is listed, and a dod older than its newest release judges nothing.
A broken marker around the standard's block in `AGENTS.md` stops the run, and other faults of that file are only listed.
Once the rules that need no test are met, dod runs the tests, as [below](#test-layers). They run with no network too.
From a copy of this repository:

```sh
cargo install --locked --path crates/dod
cd /path/to/a/project && dod check
```

dod builds copies of the change and of main in a temporary folder and runs the tests in the change's copy, so a check takes as long as those do.

The report holds each rule's result, the score, the verdict, the rules it did not check, the languages it cannot judge and how to fix each refusal.
`dod report` prints the same report without refusing.
`dod check --static` refuses only on the rules that need neither a test nor GitHub. It is quicker, and it is not the gate.
With `--json <file>`, either command also writes the report as JSON, to a file outside the project.
`dod release <tag>` judges the checked-out commit as the release of that tag: the tag names the version in the files, every part is there, and each Rust program prints that version.
`dod block` prints the standard's block for a project's `AGENTS.md`.

`dod check` and `dod release` exit 0 on a pass, 1 on a refusal and 2 when it could not judge.

### Test layers

A project with code names one command for each of six test layers, in a table in `AGENTS.md`:

```markdown
## Test layers

| Layer | Command | Runs |
|---|---|---|
| static | `dod check --static` | gate |
| unit | `cargo nextest run --lib --bins` | gate |
| integration | `cargo nextest run --test 'int_*'` | gate |
| property | `cargo nextest run --test 'prop_*'` | gate |
| end-to-end | `cargo nextest run --test 'e2e_*'` | gate |
| model | `tlc models/Sync.cfg` | gate |
```

dod runs the unit layer first, then the integration and property layers, and stops after a stage that fails.
A layer passes when at least one of its tests ran and every one passed. Property tests are written with proptest, and dod counts the inputs each one tried.
So far dod runs only `cargo nextest run` commands. A layer that names bats or `dod prop` reads as not run, so a project whose tests are not in Rust cannot pass the gate yet. The end-to-end and model layers are only listed.
Pin cargo-nextest beside the other tools, such as by `"aqua:nextest-rs/nextest/cargo-nextest" = "0.9.136"` under `[tools]` in `mise.toml`, and track a `Cargo.lock` with proptest 1.7 or later.
[The checks](docs/design/checks.md#tests-run) say which options a command may use and which settings count.

| Document | What it holds |
|---|---|
| [VISION.md](VISION.md) | What dod accepts and what it resists |
| [docs/idea.md](docs/idea.md) | The idea, the decisions behind it and the order of work |
| [standard/](standard/) | Each rule's words, as the report quotes them, and the block for a project's rule file |
| [docs/standard.md](docs/standard.md) | Every control, the rules they fold into and what the first version holds |
| [docs/PRD.md](docs/PRD.md) | What dod must do, what it must not do and how each requirement is shown to hold |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How dod is built, and the rules it proves. Its checks, open points and decisions are in [docs/design/](docs/design/) and [docs/decisions/](docs/decisions/) |
| [docs/BUILD-PLAN.md](docs/BUILD-PLAN.md) | The pieces dod is built in, their order and the rules each one touches |
| [proofs/](proofs/) | The Lean proofs of the judging rules, their cases, and the TLA+ specs of the design's state machines |
| [docs/research.md](docs/research.md) | The tools and projects the idea was checked against |
| [docs/prototype/model/](docs/prototype/model/README.md) | A TLA+ model of the gate, the fix loop and the settings |
| [docs/prototype/coverage/](docs/prototype/coverage/README.md) | A trial of the 95% coverage gate on real changes |
| [docs/prototype/layers/](docs/prototype/layers/README.md) | A trial of the six test layers on roj, done by hand |

Each planning document carries a `Status:` line. Read the first one to start: `VISION.md`.

## License

[MIT](LICENSE)
