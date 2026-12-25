# dod

One written standard for a project, a program that proves a project meets it, and a skill that lets an agent close the gaps.

dod is being planned. Nothing is built yet, so there is no command to run.

| Document | What it holds |
|---|---|
| [VISION.md](VISION.md) | What dod accepts and what it resists |
| [docs/idea.md](docs/idea.md) | The idea, the decisions behind it and the order of work |
| [docs/standard.md](docs/standard.md) | Every control, the rules they fold into and what the first version holds |
| [docs/PRD.md](docs/PRD.md) | What dod must do, what it must not do and how each requirement is shown to hold |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How dod is built, and the rules it proves. Its checks, open points and decisions are in [docs/design/](docs/design/) and [docs/decisions/](docs/decisions/) |
| [docs/BUILD-PLAN.md](docs/BUILD-PLAN.md) | The pieces dod is built in, their order and the rules each one touches |
| [proofs/tla/](proofs/tla/) | The TLA+ specs of the design's state machines |
| [docs/research.md](docs/research.md) | The tools and projects the idea was checked against |
| [docs/prototype/model/](docs/prototype/model/README.md) | A TLA+ model of the gate, the fix loop and the settings |
| [docs/prototype/coverage/](docs/prototype/coverage/README.md) | A trial of the 95% coverage gate on real changes |
| [docs/prototype/layers/](docs/prototype/layers/README.md) | A trial of the six test layers on roj, done by hand |

Each planning document carries a `Status:` line. Read the first one to start: `VISION.md`.

## License

[MIT](LICENSE)
