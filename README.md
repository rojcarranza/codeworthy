# dod

One written standard for a project, a program that proves a project meets it, and a skill that lets an agent close the gaps.

dod is being built, one piece of the [build plan](docs/BUILD-PLAN.md) at a time. There is no release yet.

So far `dod check` runs rustfmt on the tracked Rust files of a Git repository, and no other rule is checked.
The project pins an exact Rust release in a tracked file, such as `channel = "1.97.0"` in `rust-toolchain.toml`; [the checks](docs/design/checks.md#pins) say which files count.
Without a pin, or with a rustfmt of another release, the format check reads as not run and dod refuses.
From a copy of this repository:

```sh
cargo install --locked --path crates/dod
cd /path/to/a/project && dod check
```

It exits 0 on a pass, 1 on a refusal and 2 when it could not judge.

`sh scripts/names.sh` looks for names that only the owner has in dod's standard, program and skill, at the last commit.
It reads them from `~/.config/dod/names`, one name a line, or from the file `DOD_NAMES_FILE` names.
A name matches a whole word on one line. Letters outside ASCII match only as written, so list such a name in each of its spellings.
With no list it reads as not run and exits 2.

On GitHub a pull request from a branch of this repository is scanned with the list in the repository's secret `DOD_NAMES`.
One from a fork is given no list, because each finding would tell its author that a guess is listed, so its names check fails as not run.
A fork can also edit that check, so its result proves nothing.
Before merging one, or pushing its commits to a branch here, scan it on your own computer, from an up-to-date `main`:

```sh
git fetch origin pull/<number>/head
sh scripts/names.sh FETCH_HEAD
```

The result holds for that commit alone, so scan again after each new push.

| Document | What it holds |
|---|---|
| [VISION.md](VISION.md) | What dod accepts and what it resists |
| [docs/idea.md](docs/idea.md) | The idea, the decisions behind it and the order of work |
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
