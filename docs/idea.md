# The idea behind dod

Status: draft

## In one sentence

dod is one written standard, a small program that proves a project meets it, and a skill that lets any coding agent close the gaps.
Existing, proven tools do the checking.

The program reads a project, new or existing, and tailors what depends on it.
It calls no model and asks no questions.
It prints a compliance report and a hand-over for the agent: ordered fixes, a done-when check for each and a never list.
The report is the contract: the program writes it, the agent fixes what it names and the project's owner approves one pull request.

```mermaid
flowchart LR
  project[A project] --> program[dod runs the pinned tools]
  program --> report[Report and hand-over]
  report --> agent[An agent fixes the gaps]
  agent --> project
  report --> owner[The owner approves one pull request]
```

## The problem it answers

A project that coding agents work in needs one standard they can follow and a way to show they followed it.
The standard should improve quality, security, reliability, readability and maintainability.
It covers the rule files and documents, tests and coverage, lint and limits, secrets and scans, and the agent's own commands.
It should work for the languages the owner uses and for Claude Code, Copilot and Codex.

Today's [baseline](https://github.com/rojcarranza/baseline) is the earlier attempt.
dod is a new project with its own repository, not a new version of it.
baseline stays as it is, and moving projects across is later work, after dod is done.
PraiseLineup, a Swift app, is planned as the first project dod is piloted on, and [roj](https://github.com/rojcarranza/roj) follows it. The owner may change which project comes first.

## How it fits roj, the three agents and the article

roj runs dod's gate and keeps the output as proof.
roj also loads dod's skill.
dod stays its own program and works where roj is absent.
One guard script serves Claude Code, Copilot and Codex: each passes the command as JSON, and exit code 2 refuses it.
The rule file's budget follows the article [Your AGENTS.md is a neural net](https://blog.kunchenguid.com/p/your-agentsmd-is-a-neural-net).

## Decisions

The owner answered each of these. The full standard is in [standard.md](standard.md).

| # | Question | Decision | What it gives up |
|---|---|---|---|
| 1 | Who is it for? | A core any project can adopt, with the owner's own tools as a separate pack. | One single list. |
| 2 | What does a 95 to 100% coverage floor bind? | A change is refused under 95% of its changed lines. 100% is printed as the target. | Changes that were only listed before are now refused. |
| 3 | Which languages come first? | Rust, Shell and dod's own language, which the design picks. **Changed Dec 19, 2026:** Swift joins next and Python follows it. **Changed Dec 20, 2026:** PraiseLineup is the first pilot and roj follows it, so the pilot needs Swift. **Dec 21, 2026:** the owner may change which project is first, and the pilot then needs that project's languages. `[NEEDS CLARIFICATION: whether Swift joins the first version, which the PRD decides]` Each other language joins with the first project that uses it. | Reach at the start. Python moves from next to third. |
| 4 | Does a project need [backpass](https://github.com/kunchenguid/backpass)? | No. It is used only inside dod's own repository. | A project's rule file is not trained from its sessions by the standard. |
| 5 | Does the standard carry a `.no-mistakes.yaml`? | No file, and the standard says nothing about AI review. A project may still use [no-mistakes](https://github.com/kunchenguid/no-mistakes). | The report cannot show a project whose changes no second agent reads. |
| 6, 15 | Where does it live, and what is it called? | A new public repository named dod, short for definition of done. **Changed Dec 20, 2026:** it was first named codeworthy, after seaworthy: inspected, and found fit to ship. | Today's baseline is not evolved in place. |
| 7 | What else joins? | Mutation testing on changed code, run on demand. | A wider security scanner, a complexity limit, a duplication check and an update tool stay out. |
| 8 | What does refusing skipped tests refuse? | Focus markers and bare skips. A skip with a condition and a reason is counted. | A stricter rule with no skips at all. |
| 9 | How much does dod do itself? | It owns the standard, the report and the hand-over, and runs existing tools. | Control over each check. |
| 10 | Which secret scanner? | One dedicated scanner, betterleaks or gitleaks, and none of its own. | A check that needs no extra tool. |
| 11 | Which more kinds of test join? | **Changed Dec 19, 2026:** all six layers in every project: static checks, unit, integration, end-to-end, property and model. Each has one command and at least one test that ran and passed, and a missing layer is a fail. (Dec 15: declared test layers, and at least one functional test.) | A required contract test, the host's code scanning and a policy engine. A list of journeys the owner approves, which was recommended and not chosen. Small projects also need a property test and a model. |
| 12 | Who installs the tools? | Each project pins exact versions, a tool manager installs them and dod checks the match. | A program that needs nothing else installed. |
| 14 | What is in the first version? | 12 rules and six program jobs, proven on dod first. **Changed Dec 20, 2026:** the first pilot is PraiseLineup, judged on whether dod helps, and roj follows it. (Before: proven on dod and then roj.) **Dec 21, 2026:** the owner may change which project is first, and the vision names none. The program only checks, and the agent writes every file. Question 13, who writes files, folded into this one. | Documents, dependencies, workflows, the agent guard and the pack wait. |
| 16 | What holds a private project? | A stored proof of each passed gate and the agent's guard, which refuses a push without one. This comes after the first version. | The host's own refusal. A merge on the website, a push from another computer and two changes that only fail together stay open. |
| 17 | What may a pack hold? | It may bring plug-ins, code that runs inside dod. After the first version. **Dec 21, 2026:** a plug-in calls no model. | A smaller and safer pack of settings only. |
| 18 | Where does a report live? | In the pull request. Nothing is kept in the project. **Dec 21, 2026:** the report gives a score, and the owner may add a badge to the project. | A report that can be read without the host. |
| 19 | Which documents must every project keep? | A decision log only, as control F8, after the first version. | A required product document and architecture file. |
| 20 | When may a change say that one of its own lines needs no test? | Never. Up to 5% untested is the only allowance. Asked with the first draft of [PRD.md](PRD.md) and answered on Dec 20, 2026. | A line with a good reason gets no way out, so one such line refuses a change under 20 lines. A short list of accepted reasons in main's settings, which was recommended and not chosen. |

Also ruled: no rule asks for a nightly run on the main branch.

### Changed on Dec 19, 2026

The owner read Addy Osmani's article on testing for coding agents and chose a fixed rule. Two earlier answers changed, and the standard follows them in [standard.md](standard.md) (T9, T10, T13, T14).

- Question 11: from declared layers plus one functional test, to all six layers required in every project. What the rule proves: each layer exists, runs and passes on every change. What it does not prove: that the important journeys are covered, because one passing test is enough for a layer. C2, a model run that fails on purpose (T14), the skill's end-to-end test for each key flow, and mutation testing on demand cover part of that.
- Question 3: Swift joins next, and Python follows it.

The same answer chose how a hook guards tests (G3): on end-to-end tests from the start, and on every test file once the project passes all six layers. The guard comes after the first version, as questions 14 and 16 ruled.

Kept: mutation testing on demand, contract tests optional, no nightly rule, no AI review in the standard.

Open, marked in [standard.md](standard.md): `[NEEDS CLARIFICATION]` what a project with no code of its own does; how the program knows a test is a property test; the property-testing tool for Swift; how the model checker is pinned; whether the first version still has six program jobs. Where the end-to-end layer and the model run was open too, until the owner's answer of Dec 21, 2026.

### Changed on Dec 20, 2026

The owner restated the goal: dod is a definition of done that checks whether a project is technically ready to ship to production and built well. [VISION.md](../VISION.md) carries the wording, which the owner approved on Dec 21, 2026.

- Questions 3 and 14: PraiseLineup is the first pilot, judged on whether dod helps, and roj follows it.
- Question 20: a change never says that one of its own lines needs no test, and up to 5% untested is the only allowance. C2 in [standard.md](standard.md) and CHG-3 in [PRD.md](PRD.md) follow it. `[NEEDS CLARIFICATION: VISION.md, approved the next day, still says such a line carries a marker with a reason. Only the owner changes an approved document, so the sentence waits for their word]`

### Changed on Dec 21, 2026

The owner answered eleven hard cases on the draft of [VISION.md](../VISION.md), which carries the wording, and approved the vision the same day. The standard does not hold all of them yet, and [standard.md](standard.md) lists what is owed.

- A project that joins with older gaps reads as done once every change since then passes the gate, and the report lists the older gaps.
- Done includes what was asked for: each change names its issue, each acceptance line names a test, and dod checks that those tests exist and passed. These are new rules.
- Done includes the release: a version and a tag, a changelog entry, release notes, a written way to roll back, and crash reports where the project needs them. These are new rules.
- Question 18: the report gives a score, the number of rules met, and the owner may add a badge to the project.
- dod has no command that lets a change past a refusing gate, not for an urgent fix and not on the owner's word.
- Question 11: all six layers stay required. The gate runs four of them, and each project's owner decides where and when the end-to-end tests and the model run. The owner chose that scope with the vision's approval.
- A rule about how an agent works, such as the size of the rule file, is a rule like any other and never advice. The standard's four lines of guidance, A1 to A4, are therefore rules the agent must follow, and the standard owes them that kind. The owner added the same day that this is the mission and not a condition: dod has a set of rules that agents follow, and the vision's opening now says so.
- Question 17: a pack's plug-in calls no model.
- Every project answers to the latest version of the standard. This changes one of the two points the model settled, and a new version can now change the verdict on an unchanged project.
- A rule passes, or is set aside as not applying, only on proof dod can verify. Control S3 only reads a line in the profile, so it cannot pass as it stands.
- The owner added the same day: where no program can check a rule, the rule stays as a rule for agents to follow. It is not dropped. It is no part of the verdict, so done does not wait on it.
- Questions 3 and 14: the vision names no pilot project, and the owner may change which project is first. A rule does not leave the standard because a pilot found no fault with it.

### Proposals that stand unless the owner says no

These were put forward with the answers above and have had neither a yes nor a no.

1. "Review in backpass", part of the answer to question 4, means backpass's own review step inside dod.
2. A private project's report lists the three ways around the stored proof.
3. Plug-ins have four limits: one may add a check and never loosen a core one; the project names the pack at an exact version with a checksum; a plug-in that fails to load reads as not run, and a gate then refuses; and the report prints its results under the pack's name.
4. Decision records live in `docs/adr`.

More came with the product requirements, and section 12 of [PRD.md](PRD.md) lists them.

## Order of work

```mermaid
flowchart TB
  subgraph pre[Before building]
    direction LR
    idea[1 Idea: VISION.md] --> prd[2 PRD: docs/PRD.md]
    prd <--> spike[2a Prototype or spike]
    prd --> design[3 Design: docs/ARCHITECTURE.md]
    design --> log[3a Decision log]
    design --> structure[3b Code structure plan]
    design --> plan[4 Build plan: docs/BUILD-PLAN.md]
  end
  subgraph during[Building]
    direction LR
    rules[AGENTS.md from baseline] --> build[5 Build, one piece at a time]
    build --> converge[Compare the code with the PRD and design]
    converge -- gaps --> build
  end
  subgraph post[After building]
    direction LR
    release[6 Release and changelog] --> docs[Docs] --> retro[Retrospective] --> refresh[Refresh VISION.md, AGENTS.md and decisions]
  end
  pre -- build plan approved --> during
  during -- converged --> post
```

"AGENTS.md from baseline" means today's baseline, because dod cannot check a project before it is built.
The rule that holds until the build plan is approved is in [AGENTS.md](../AGENTS.md).

## Still open for the design

| Subject | What is open |
|---|---|
| Whole-project coverage | C3 in [standard.md](standard.md) says it is printed and may not fall, and the same document cuts the program's job of comparing it with main. |
| The decision log's folder | Proposal 4 says `docs/adr`, and the plan-first rule for dod's own planning names `docs/decisions/`. |
| The program's language and shape | Rust as one binary, or Python. It must suit plug-ins. |
| How a plug-in is loaded | In the same process, or as a program of its own, as Terraform does. |
| How a language is added | A data file per language, or code per language. |
| The report's machine form | JSON or SARIF, and what roj stores. |
| How the vision skill is installed | Its installer needs Node, and its review board starts a local web page. A locked-down computer may have neither. |
| How projects move from today's baseline | The order, after dod is done. |
| Windows and Git Bash | How the program and the tools run there. |
| backpass inside dod | How the repository trains the rule text it ships. A lesson becomes a lint step or a test first, and a written rule last. |
| When a private project's branch takes in main | The host does not hold it there on a free plan. |
| A linter's own settings file | How main's copy is read, so that the stricter setting counts there too. |
| Where slow tests run | The whole suite, and tests that need a network or a simulator, need a moment: the gate, or before a release. |
| The six layers | `[NEEDS CLARIFICATION]` How a project declares where its end-to-end and model layers run, which each project's owner decides since Dec 21, 2026; what a project with no code of its own does, how the program knows a test is a property test, the property-testing tool for Swift, how the model checker is pinned, and whether six program jobs still suffice. |
