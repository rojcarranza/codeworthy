# dod: product requirements

Status: draft

This document says what dod must do, what it must not do, and how each requirement is shown to hold.
[VISION.md](../VISION.md) says why it exists, [idea.md](idea.md) holds the owner's decisions, and [standard.md](standard.md) holds every control.
How the program is built belongs to the design, in `ARCHITECTURE.md`.
Nothing is built yet.

The first draft was written on Dec 16, 2026.
Since then the owner required all six test layers, changed the pilot and the name, answered question 20 and approved the vision, and this text follows those decisions.
Where a decision leaves a point open, the line carries a `[NEEDS CLARIFICATION]` marker.
Section 12 lists what the owner still has to answer, and section 11 what the design settles.

## 1. The problem

An owner of several projects lets coding agents write most of the changes.
Four things go wrong, and none of them shows in the change itself.

| What goes wrong | What it looks like |
|---|---|
| An agent's claim proves nothing. | "All checks pass" can mean that a check never ran. |
| A check is loosened unseen. | A change lowers a limit and brings the code that needs it, in one merge. |
| Two changes pass alone and break main together. | Each was tested without the other. |
| Computers disagree. | The same change passes with one version of a tool and fails with the next. |

The gaps are real in good projects too.
In a trial, 8 of 10 merged changes of [roj](https://github.com/rojcarranza/roj) had under 95% of their changed lines run by a test, and nothing said so.
Section 9 has the numbers.

## 2. Who it is for

| Who | What they need |
|---|---|
| The owner of several projects | One standard for all of them, and a result they can trust without reading every line. |
| A coding agent: Claude Code, Copilot or Codex | An ordered list of fixes, with a check for each that says when it is done. |
| Anyone who adopts dod | A core that asks for nobody else's tools, names or habits. |

The first two come first.
The third is why the core stays free of the owner's own tools.

## 3. How it works

dod is three things: one written standard, a program that checks a project against it, and a skill that lets an agent close the gaps.
The program only checks. The agent writes every file. The owner approves one pull request.
dod owns one thing: the verdict on whether a project is done.
Done means technically ready to ship to production and built well, and every rule in the standard is there for one of those two reasons.

```mermaid
flowchart LR
  main[main's settings] --> program
  change[The change] --> program
  tools[Pinned tools] --> program
  program[dod checks] --> report[Report]
  program --> handover[Hand-over]
  handover --> agent[The agent fixes]
  agent --> change
  report --> owner[The owner approves the pull request]
```

One change, from the first check to the merge:

```mermaid
sequenceDiagram
  participant C as dod
  participant A as Agent
  participant H as Host, such as GitHub
  participant O as Owner
  A->>C: check my change
  C-->>A: report and ordered fixes
  Note over A: fixes one gap at a time
  A->>C: check again
  C-->>A: no gap left
  A->>H: push and open a pull request
  Note over H: runs dod on a branch that holds all of main
  H-->>O: the report, in the pull request
  O->>H: approve and merge
  Note over H: refuses the merge when the check failed or main moved on
```

Every check gives one of five results, and a gate treats them differently:

```mermaid
flowchart LR
  check[One check] --> pass[pass]
  check --> fail[fail]
  check --> na[does not apply, on proof]
  check --> notrun[not run]
  check --> stated[stated: only an agent's line says so]
  pass --> go[The gate lets it through]
  na --> go
  fail --> stop[The gate refuses]
  notrun --> stop
  stated --> listed[Listed, and never counted as met]
```

## 4. What it must not do

- It calls no model and asks no questions.
- It writes none of the project's files, and it never commits, pushes or opens a pull request.
- It has no command that lets a change past a refusing gate, not for an urgent fix and not on the owner's word.
- It downloads and installs no tool. A tool manager does that.
- It has no linter, formatter, type checker or scanner of its own. It keeps a small check only where no tool exists, such as a line count.
- It keeps no report in the project.
- It does not ask a project for a nightly run, an AI review, a `.no-mistakes.yaml`, backpass, a product document, an architecture file, contract tests or a policy engine.
- It does not replace today's baseline yet. Moving projects across is later work.

## 5. The first version

Twelve of the standard's 16 rules come first.
"Refuses" means the change cannot merge. "Lists" means the report names it and the merge can go on.

| Rule | Refuses | Lists |
|---|---|---|
| Rule file | nothing | A second rule file, over 1,500 words, a path that does not exist, a changed standard's block, a missing setup, gate or single-file command, and where secrets live, as stated |
| Tests run | A test that fails in a layer the gate runs, and a missing layer: one of the six with no command, or with no test that ran and passed | Unit tests over 60 seconds |
| Honest tests | A focus marker, a skip with no condition or reason, a retry setting. An expected failure counts like a skip | Each skip that has both, a test that checks nothing, a fixed sleep, a unit test that starts a program |
| Fixes bring tests | nothing | A change to code that changes no test |
| Coverage | Under 95% of the changed lines run by a test | Each changed line no test ran, and the whole project's figure |
| Format | Anything the formatter would change | nothing |
| Lint | A new finding on a changed line, function length included | The number of older findings |
| Types | A type error or a failed build, where the language has them | nothing |
| Files | A change that takes a code file over 1,000 lines, or adds a built binary | A code file from 500 lines, and one already over 1,000 |
| Secrets | A secret the scanner finds in the change | An `.env` file that git does not ignore |
| Proven merge | A failed check, or a branch that lacks part of main | A host merge rule that is missing or weaker |
| Exceptions | nothing | Skips, expected failures, silenced checks, deleted tests, looser settings and stated claims |

The owner's answers of Dec 21, 2026 ask for rules the standard does not hold yet.
One is what was asked for: each change names its issue, and each acceptance line in that issue names a test that exists and passed.
The other is the release: a version and a tag, a changelog entry, release notes, a written way to roll back, and crash reports where the project needs them.
`[NEEDS CLARIFICATION: whether either joins the first version]`

The first version serves Rust, Shell and the language dod itself is written in.
`[NEEDS CLARIFICATION: whether Swift joins the first version. The first planned pilot is a Swift app, and question 3 in the idea leaves this to this document]`
It runs on macOS and Linux.

| Check | Rust | Shell |
|---|---|---|
| Format | rustfmt | shfmt |
| Lint | clippy | shellcheck |
| Types and build | the compiler | does not apply: Shell has none |
| Tests | cargo-nextest | bats |
| Coverage | cargo-llvm-cov | kcov or bashcov, the design picks |
| Function length | clippy | does not apply: no tool found |

The table names the tools that [research.md](research.md) found for each check, and the design confirms each pick.
`[NEEDS CLARIFICATION: whether "no tool found" is proof that function length does not apply to Shell. The owner answered on Dec 21, 2026 that a rule is set aside only on proof dod can verify]`

All six test layers are required since Dec 19, 2026, and this table predates that.
`[NEEDS CLARIFICATION: the property tool for each first language, and how the model checker is pinned. The standard cites proptest for Rust and names no tool for Shell]`

dod's own language gets the same checks once the design has picked it.

## 6. Requirements

Each requirement is shown to hold in one or more of five ways:

| Way | What it is |
|---|---|
| Sample | A small sample project with one planted fault, beside the same project without it. The expected report is typed by hand. |
| Real run | A recorded run on a pull request of dod or of a project it is piloted on, or the recorded run that the requirement names. |
| Host trial | A pull request on GitHub that GitHub must refuse to merge. |
| Model | The [TLA+ model](prototype/model/README.md) of the gate, the fix loop and the settings. |
| Reading | Someone reads the text against the requirement. |

Each requirement starts as "not built".
The pull request that builds one changes its state here and links the proof.

### The program

| ID | Requirement | Shown by | From | State |
|---|---|---|---|---|
| RUN-1 | Every check reads as pass, fail, does not apply, not run or stated. A check passes, or is set aside as not applying, only on proof dod can verify. | Sample: one for each result. `[NEEDS CLARIFICATION: what counts as proof that a rule does not apply]` | Idea, vision | not built |
| RUN-2 | A gate refuses when a check it holds reads fail or not run. Stated never counts as met. | Sample: a missing tool, a failing check, a stated claim. | Idea | not built |
| RUN-3 | The same commit, tools and system give the same report on any computer. | Sample: two computers with macOS and two with Linux. Each pair's reports differ only in times. `[NEEDS CLARIFICATION: whether macOS and Linux must also give the same verdict as each other. The vision says the same project and standard get the same verdict, and names no system]` | Idea, question 12 | not built |
| RUN-4 | It calls no model, asks no question and reads no typed input. | Sample: with the network off and no input, only the host's merge rule reads as not run. | Idea | not built |
| RUN-5 | It leaves the project's files as they were. | Sample: git reports the same state before and after. | Question 14 | not built |
| RUN-6 | A tool that is missing or differs from its pin reads as not run, with both versions named. | Sample: a tool one version off. | Question 12 | not built |
| RUN-7 | The cheapest checks run first: static checks, then small tests, then medium tests. All faults of a stage are listed, and the later stages read as not run. | Sample: a format fault and a lint fault together, with tests that would fail. | [Standard](standard.md), proposal 9 in section 12 | not built |
| RUN-8 | No command or option lets a change past a refusing gate, not for an urgent fix and not on the owner's word. | Sample: every command and option, run on a failing sample, still refuses. Reading: the program's own help text. | Vision | not built |

### The project's settings

| ID | Requirement | Shown by | From | State |
|---|---|---|---|---|
| SET-1 | Every project answers to the latest version of the standard, and none stays behind on an old one. The report names the version its verdict holds for. | Sample: a report names its version, and a newer version of the standard changes the verdict on an unchanged project. `[NEEDS CLARIFICATION: how every computer and the host agree on which version is the latest. The model shows that the fix loop never ends with a version per computer, and it was not run again for this answer]` | Vision. Before Dec 21, 2026: each project named its version | not built |
| SET-2 | Each project pins the exact version of every tool, in the tool manager's files or the language's own lock file. dod reads them and never runs the tool manager. | Sample: each kind of pin file. | Question 12 | not built |
| SET-3 | Where main and the change set a check differently, the stricter setting counts. | Sample: a change that lowers a limit and needs it, and one that raises a limit and fails it. Both are refused. Model: both promises hold. | Model | not built |
| SET-4 | Every setting looser than the standard is listed in every report, until it is back. | Sample: a lowered coverage floor on main. Model: a clean report is true only this way. `[NEEDS CLARIFICATION: whether the coverage floor is a setting a project may lower at all. The owner answered in question 20 that up to 5% untested is the only allowance, and that question was about what a change says of its own lines]` | Model | not built |
| SET-5 | The standard's block in the rule file matches word for word. A changed block is listed, with the right text beside it. | Sample: one word changed, and one line cut to save words. Model: the fix loop ends only this way. | Model | not built |
| SET-6 | Each project names all six test layers in the rule file, with one command each, and each layer has at least one test that ran and passed. A missing layer is a fail. The gate runs four: the static checks and the unit, integration and property layers. The project's owner decides where and when the end-to-end tests and the model run. | Sample: a layer with no command, and a layer whose command runs no test. Both are refused. `[NEEDS CLARIFICATION: how a project declares where its end-to-end and model layers run, and what the gate prints for a layer that runs after the merge]` | Question 11, vision | not built |

### The change

| ID | Requirement | Shown by | From | State |
|---|---|---|---|---|
| CHG-1 | The gate judges the change. An older gap is listed and never refuses, except that tests, types and format judge the whole project. | Sample: an old lint finding and an old long file beside a clean change. | Question 14, proposal 2 in section 12 | not built |
| CHG-2 | Under 95% of the changed lines run by a test refuses the change. The report prints 100% as the target and names each line no test ran. | Sample: a change just under, one at 95% and one at 100%, in each language. Real run. | Question 2 | not built |
| CHG-3 | A change can never say that one of its own lines needs no test. dod reads no such mark. A changed line of code still counts as untested when it carries the coverage tool's own exclusion mark, and when it is in the ordinary build but left out of the coverage build, as Rust code under `#[cfg(not(coverage))]` is. Up to 5% of the changed lines may stay untested, and that is the only allowance. `[NEEDS CLARIFICATION: VISION.md, approved on Dec 21, 2026, still says a line no test should cover carries a marker with a reason. Question 2 in section 12 asks whether that sentence changes]` | Sample: an untested line that carries the coverage tool's own exclusion mark, in each language whose tool has one, and a Rust line under `#[cfg(not(coverage))]`. Each line is named and counts as untested. `[NEEDS CLARIFICATION: how a changed line counts when no build that dod runs holds it: code for another system, such as Rust code for Windows while dod runs only on macOS and Linux, or code behind a build option that is off. The trial found that code for another system is not measured]` | Question 20 | not built |
| CHG-4 | A focus marker, a skip with no condition or reason, and a retry setting refuse the change. An expected failure counts like a skip. | Sample: one of each, in each language whose test runner has it. | Question 8, controls T2 and T3 | not built |
| CHG-5 | A change to code with no change to a test is listed. So is each deleted test and each silenced check. | Sample: one of each. | Controls T12 and L4, proposal 3 in section 12 | not built |

### The merge

| ID | Requirement | Shown by | From | State |
|---|---|---|---|---|
| MRG-1 | One command is the gate. The agent runs it before a push, and the host runs the same one on the pull request. | Real run: both reports show the same results. | Control W1 | not built |
| MRG-2 | On a public project the host refuses to merge a change that failed, or a branch that lacks part of main. | Host trial: a failing change, a branch behind main, and two changes that pass alone and fail together. Model: main always passes. | Model, question 14, proposal 1 in section 12 | not built |
| MRG-3 | The report reads the host's merge rule and lists what is missing from it. On a public GitHub project it reads a ruleset with no sign-in. Classic branch protection, GitHub's older kind of merge rule, needs a sign-in. | Sample: recorded answers with a ruleset, with classic branch protection and with no rule. Real run. `[NEEDS CLARIFICATION: what the report shows for classic branch protection when it has no sign-in]` | Control X5, section 9 | not built |

### The report and the hand-over

| ID | Requirement | Shown by | From | State |
|---|---|---|---|---|
| RPT-1 | The report shows each of the 12 rules with its results, and for each check the tool, its version, what it read and how long it took. It names the four rules it does not check yet. | Sample: the full report, typed by hand. | Idea | not built |
| RPT-2 | The hand-over lists the fixes in order, each with a command that shows it is done, and ends with what the agent must never do. | Real run: an agent that gets only the hand-over closes every gap of a sample project, and the next report is clean. | Idea | not built |
| RPT-3 | The never list forbids lowering a setting, deleting or emptying a test, editing the standard's block, and skipping the gate. | Sample: the full hand-over, typed by hand. | Question 8, model | not built |
| RPT-4 | A result that rests only on an agent's line prints as stated, with the line. | Sample: the line that says where secrets live. | Idea | not built |
| RPT-5 | The report lives in the pull request and gives a score, the number of rules met. The project keeps nothing of it but a badge its owner may add. | Real run: the report and its score are readable from the pull request. `[NEEDS CLARIFICATION: how the score counts a rule that does not apply, and where a badge reads the score from]` | Question 18, vision | not built |
| RPT-6 | The report names each language in the project that dod cannot judge yet, and what that leaves unchecked. | Sample: a Rust project with a Python file. `[NEEDS CLARIFICATION: whether such a project can read as done]` | Question 3 | not built |
| RPT-7 | The report gives the verdict: the project is done, or exactly what is left. A project is done when it meets every rule that applies to it and that a program can check. One that joined with older gaps is done once every change since then passed the gate, and the report lists the older gaps. | Sample: a project with no gap, one with a gap, and one with older gaps only. `[NEEDS CLARIFICATION: what the verdict says while the first version checks 12 of the rules, and how the report tells an older gap from a new one for a tool that keeps no list]` | Vision | not built |

### The skill

| ID | Requirement | Shown by | From | State |
|---|---|---|---|---|
| SKL-1 | One skill, `/dod`, takes an agent from the first report to one pull request the owner can approve. | Real run: one session each in Claude Code, Copilot and Codex closes a planted gap. | Idea | not built |
| SKL-2 | It carries the rules no program can check, as rules the agent must follow and never as advice. The first four: a failing test before the code, evidence before a claim, the cause before the fix, and a lesson becomes a lint step or a test before a written rule. They are no part of the verdict, and done does not wait on them. | Reading. `[NEEDS CLARIFICATION: how the report and the hand-over show a rule for agents, a kind the standard still owes]` | Controls A1 to A4, vision | not built |
| SKL-3 | It runs mutation testing on the changed code when asked. It never refuses a change. | Real run: one Rust change. | Question 7 | not built |

### The core

| ID | Requirement | Shown by | From | State |
|---|---|---|---|---|
| OPN-1 | The standard, the program and the skill name no tool, person or address that only the owner has. A personal, a private and a work project answer to the same core. | Reading. Real run: a project by someone else is checked with no change to dod. | Question 1, vision | not built |
| OPN-2 | dod passes its own standard before it judges another project. | Real run: dod's main. | Question 14 | not built |
| OPN-3 | Each rule says in plain words what it checks and how to show it is met, for both of its readers: a person and a coding agent. | Reading: each rule's text in the standard, the report and the hand-over. | Vision | not built |

## 7. When the first version is done

1. Every requirement in section 6 has its proof linked.
2. dod's main passes all 12 rules.
3. dod is then piloted on a real project and judged on whether it helps that project get ready to ship. PraiseLineup is planned first and roj follows it, and the owner may change which comes first. A rule does not leave the standard because a pilot found no fault with it.
4. dod's repository and each pilot have the merge rule, and the host refused a planted fault in each. `[NEEDS CLARIFICATION: a pilot that is a private project. The host may offer no merge rule there, and the stored proof for private projects comes after the first version]`
5. The project's owner says so.

What must have passed through it first is question 21, still to come.

## 8. What comes later

| What | What starts it |
|---|---|
| Four rules: documents (a decision log among them), dependencies, workflow files, and the agent guard | The first version is done |
| A change's new or changed tests run against main's code, control T15 | After the first version, because it adds a job to the program |
| Private projects: the program stores a proof of each passed gate, and the agent's guard refuses a push without one | The first private project |
| Packs: an owner's own tools, which may bring plug-ins | After the first version |
| Swift, then Python, then other languages | Swift is next, unless it joins the first version. Each other language joins with the first project that uses it |
| Windows | The first project that needs it |
| Projects move over from today's baseline | The owner, once the first version is done |

A private project's report lists the three ways round its proof: a merge on the website, a push from another computer, and two changes that only fail together.
This is proposal 2 in [idea.md](idea.md), and the owner has not answered it.

The idea proposes four limits for a plug-in, as its proposal 3, and the owner has not answered them:

1. It only adds checks, and never loosens one of the core.
2. The project pins its exact version with a checksum.
3. One that fails to load reads as not run, so the gate refuses.
4. Its results print under the pack's name.

The owner answered on Dec 21, 2026 that a plug-in calls no model.

## 9. What the trials showed

Both trials ran on Dec 16, 2026. [The coverage trial](prototype/coverage/README.md) has every number.

**The 95% gate would have refused 8 of roj's 10 merged code changes.**
Every test of every change passed.
Tests ran 87.7% of the 13,193 changed lines.
The eight refused changes were 972 tested lines short of the floor between them.
Two of the eight are refactors that moved old untested code, so moved code counts as changed.

**Most untested lines could have had a test.**
One reader sorted 40 of the 647 untested places, picked at random.
An ordinary test could reach 30 of them. About 6 had a good reason to stay untested, such as undoing a failed write.

**Shell coverage works on both systems.**
bashcov on macOS and kcov on Linux gave the same answer for each line of one of roj's scripts.

**GitHub shows a public project's ruleset to anyone, and not its classic branch protection.**
GitHub answers a read of the rulesets on roj's main with no sign-in.
It refuses a read of classic branch protection, its older kind of merge rule, without one.
On Dec 16, 2026, roj had no active rule and no required check on main, as [research.md](research.md) records.

## 10. Risks

| Risk | What limits it |
|---|---|
| A covered line is not a checked line. One study found weak checks or none in [80.2% of agents' test changes](https://arxiv.org/abs/2606.18168). | Tests that check nothing are listed, and mutation testing runs on demand. |
| In a change under 20 lines, one untested line is enough to refuse it, even a line with a good reason. | Nothing. The owner chose this in question 20. A pass then never rests on a line that a change excused for itself, as CHG-3 says. 13 of baseline's 47 code changes added fewer than 20 lines. |
| A refactor that moves untested code is refused. | The agent adds the tests first, in a change of their own. |
| The tool manager rests on one main author. | dod only reads its files, so another can replace it. |
| The gate itself can be wrong. | A planted fault for every rule, and a clean twin beside it. |
| An owner can merge past the host's rule. | Nothing in dod. The report shows when the rule itself is missing. |

## 11. Left to the design

- The program's language and shape.
- How a language is added, and how a plug-in is loaded.
- The report's machine form, and how the host puts the report in the pull request.
- How main's copy of a linter's own settings file is read.
- Where slow tests run, how a project declares where its end-to-end tests and its model run, and what the gate prints for a layer that runs after the merge.
- How main is repaired when main itself fails the gate.
- kcov or bashcov for Shell, and betterleaks or gitleaks for secrets.
- The property tool for each first language, and how the model checker is pinned.
- How a coverage tool's own exclusion mark, or code the coverage build leaves out, is kept from taking a line out of the count. diff_cover's method, which control C2 names, skips a line that is missing from the coverage file.
- What the report shows for classic branch protection on GitHub when it has no sign-in.
- How every computer and the host agree on the latest version of the standard.
- How the report tells an older gap from a new one, for a tool that keeps no list.
- The rule file's budget. This draft lists a file over 1,500 words. The standard names no number, and the article it follows gives 5,000 tokens as an example.
- How the vision skill is installed, how projects move from baseline, Windows and Git Bash, backpass inside this repository, and when a private project's branch takes in main.

The TLA+ model is extended there whenever the design changes the gate, the loop or the settings.

## 12. Open for the owner

This document stays a draft until the owner has answered the questions and approved it.

### Questions

1. **Question 21.** What must have passed through dod before its first version counts as done: how many real changes, and whether each pilot must pass all 12 rules.
2. **The vision's coverage sentence.** [VISION.md](../VISION.md), approved on Dec 21, 2026, says a line no test should cover carries a marker with a reason. The owner answered question 20 on Dec 20, 2026: a change never says so, and up to 5% untested is the only allowance. This document and the standard follow the answer. The vision's sentence is unchanged, because only the owner changes an approved document. Does the vision's sentence change to match the answer to question 20?
3. **Swift.** Whether Swift joins the first version, since the first planned pilot is a Swift app.
4. **The first pilot.** Which project is first, and how the first version holds a pilot that is a private project.
5. **The rules added on Dec 21, 2026.** Whether what was asked for and the release join the first version or come later.
6. **The first version's verdict.** What the report says while it checks 12 of the standard's rules: done, or done for the rules it checks. And whether passing those 12 is what the vision and OPN-2 mean by dod meeting its own standard before it judges another project. And whether a project that holds a language dod cannot judge yet, which RPT-6 only names, can read as done.
7. **The score and the badge.** How the score counts a rule that does not apply, and where a badge reads the score from.
8. **Proof that a rule does not apply.** What counts as proof, which also settles a project with no code of its own and a check that no tool does for a language, such as function length in Shell. And whether control S3 gets a check a program can run or becomes a rule for agents.
9. **Rules for agents.** How the report and the hand-over show a rule no program can check.
10. **One verdict across systems.** Whether macOS and Linux must give the same verdict for the same commit and tools. RUN-3 asks for the same report only on computers with the same system.
11. **Code that no build holds.** Whether a changed line counts as untested when no build that dod runs holds it: code for a system dod does not run on, such as Windows, or code behind a build option that is off. No coverage file measures such a line.
12. **A lowered coverage floor.** Whether a project may lower the coverage floor in main's settings. SET-4 lists every looser setting in every report, and its sample is a lowered floor. The answer to question 20 says up to 5% untested is the only allowance, and it was asked about what a change says of its own lines.

### Proposals that stand unless the owner says no

The first six went to the owner with the first draft on Dec 16, 2026.
The other four are points where that draft settles something the idea leaves open, or differs from the standard without saying so. They are named here so that none passes unseen.
None has had a yes or a no.

1. On a public project the gate refuses the merge, not the push, as MRG-2 says. The first version has no guard on the owner's computer, and the agent runs the same check before it pushes.
2. The gate refuses only what a change adds and lists older gaps, as CHG-1 says. Tests, types and format still judge the whole project, because their tools cannot judge one line.
3. Every change to code with no changed test is listed, not only a fix, as CHG-5 says. The program cannot tell a fix from a feature.
4. A test that checks nothing is listed and not refused, and so is a fixed sleep. This loosens control T4 for the first version, because no Rust or Shell tool that finds them is known.
5. macOS and Linux come first, and Windows joins with the first project that needs it.
6. This document shows which requirements are built, in the State column of section 6.
7. Whole-project coverage is printed and compared with nothing. Control C3 says it may not fall, and the standard cut the program's job of comparing it with main.
8. A unit test that starts a program is listed and not refused, as the Honest tests rule in section 5 says. It is the third part of control T4, and proposal 4 named only the other two.
9. The gate finishes the stage that fails and lists all of that stage's faults, as RUN-7 says. The standard says the gate stops at the first failure.
10. An `.env` file that git does not ignore is listed and not refused, as the Secrets rule in section 5 says. Control S1 holds both the scanner and the ignored `.env` files in the gate, so this loosens it for the first version. The first draft gave no reason.
