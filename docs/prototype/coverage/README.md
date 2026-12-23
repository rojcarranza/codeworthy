# Trial: the 95% coverage gate on real changes

Status: draft

A spike for the [product requirements](../../PRD.md), run on Dec 16, 2026, with one small addition on Dec 21, 2026. It is not product code.

## What was asked

1. Can one gate at 95% of the changed lines work on real changes?
2. Can a line of Rust or Shell say that it needs no test?
3. Can Shell be measured at all?

## The gate on ten merged changes of roj

Every merged code change of [roj](https://github.com/rojcarranza/roj) was checked out in a clean clone on a Mac.
`cargo llvm-cov nextest` ran the whole suite, and diff-cover 12.0.0 scored only the lines the change added or edited.
All ten suites passed, in 7 to 35 seconds each.

| Commit | Subject | Changed lines measured | Not run by a test | Covered | Lines short of 95% |
|---|---|---|---|---|---|
| 0fd8874 | feat: add the Roj engine core | 2,136 | 357 | 83.3% | 251 |
| f024bc0 | feat: add roj update, update --undo and outdated | 1,564 | 140 | 91.0% | 62 |
| b2c58e0 | fix(remove): say edited for an edited skill | 1 | 0 | 100.0% | 0 |
| 7376c79 | refactor: turn on strict workspace lints | 933 | 101 | 89.2% | 55 |
| 6fa6bac | refactor: group each command in one file per crate | 605 | 81 | 86.6% | 51 |
| 840e638 | refactor: give each command one typed result | 448 | 11 | 97.5% | 0 |
| ac3903d | feat: add short names, search, show and try | 2,512 | 276 | 89.0% | 151 |
| 9cd595a | feat: route a need to skills | 2,223 | 325 | 85.4% | 214 |
| 629ad98 | feat(skill): add the /roj orchestrator skill | 1,960 | 208 | 89.4% | 110 |
| 613bf93 | feat: reach other hosts and run registered tools | 811 | 118 | 85.5% | 78 |
| All ten | | 13,193 | 1,617 | 87.7% | 972 |

Eight of the ten would have been refused.
The whole project at 613bf93 is covered at 88.1%, 10,055 of 11,414 lines.
7376c79 and 6fa6bac moved old code that had no test, and the moved lines count as changed.

## What the untested lines are

The nine changes with untested lines hold 647 separate untested places.
40 were picked at random, with seed 7, and one reader sorted them once. The sorting is a judgment.

| Kind | Places |
|---|---|
| An ordinary test could reach it | 30 |
| Undoing a write that failed | 3 |
| Only a system error, or cannot happen | 3 |
| A closing bracket | 3 |
| Unclear | 1 |

## Small changes

47 merged changes of [baseline](https://github.com/rojcarranza/baseline) touched its code.
13 of them added fewer than 20 lines. At that size one untested line is more than 5%.

## A line that says it needs no test

- Rust's own marker, `#[coverage(off)]`, does not compile on stable Rust 1.100.1: error E0658, an experimental feature.
- So dod would have to read such a mark itself.
- Code for another system, under `cfg(windows)`, is not compiled on a Mac. It is not measured there at all.

The owner answered on Dec 20, 2026, in question 20, that a change never says so. dod reads no such mark, and up to 5% untested is the only allowance.
The owner answered on Dec 22, 2026 that a changed line no build holds, such as the `cfg(windows)` code above, counts as untested too, inside that allowance.

## Shell

One test ran roj's `scripts/check-intent.sh` under bats 1.14.0.
bashcov 4.0.3 on macOS with Bash 3.2, and kcov 44 on Debian 13, gave the same answer for each line: 8 measured, 6 run, and the 2 lines of the failure branch not run.
Both write a Cobertura XML file, which diff-cover reads.

## Two systems' coverage files: a small trial on Dec 21, 2026

A scratch git repository held one file of ten lines on `main`.
A branch added lines 11 to 14 to it and one new file, `src/win.rs`: five changed lines in all.
Two made-up coverage files stood for two systems, and neither held `src/win.rs`.

- `linux.xml`: line 11 ran, lines 12 and 13 did not run, and line 14 is absent.
- `macos.xml`: lines 11 and 12 ran, and lines 13 and 14 are absent.

diff-cover 12.0.0 scored the change against `main` with a floor of 95%.

| Coverage files given | Printed | Exit status |
|---|---|---|
| `linux.xml` | `Missing lines 12-13`, `Total: 3 lines`, `Coverage: 33%` | 1 |
| `macos.xml` | `Total: 2 lines`, `Coverage: 100%` | 0 |
| Both | `Total: 3 lines`, `Missing: 0 lines`, `Coverage: 100%` | 0 |
| A file that holds none of the changed lines | `No lines with coverage information in this diff.` | 0 |

- The same commit and tool gave a refusal from one system's file and a pass from the other's.
- Line 13 never ran on the one system that built it. Joined with a file that does not hold it, it read as covered.
- Line 14 and `src/win.rs` are in no coverage file, so they are in no total and no list.
- A change whose lines are all missing from the coverage file passed the floor.

The owner answered on Dec 22, 2026 that every system a project names must pass on the host, and that a changed line no build holds counts as untested.
So dod joins the systems' coverage itself, and diff-cover's own join cannot be used as it is.

## What this does not show

- One project, one language and one reader.
- Coverage shows that a line ran. It does not show that a test checked anything.
- kcov on macOS was not tried.
- The trial of Dec 21, 2026 used made-up coverage files, not files from two real systems.
