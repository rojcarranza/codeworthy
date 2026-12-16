# The codeworthy standard

Status: draft

What each control asks, what holds it and which tool does the work. The decisions behind it are in [idea.md](idea.md).

## Four ways a control is held

| Way | What it does | Count |
|---|---|---|
| Gate | refuses a push | 13 |
| Guard | refuses an agent's command | 3 |
| Report | checked and counted, never refuses | 21 |
| Guide | words in the skill, not counted | 4 |

## The controls: 37 in 9 areas and 4 lines of guidance

Who does the work: an existing tool alone 11, a tool with codeworthy 7, codeworthy alone 19, words in the skill 4.
35 of the 37 controls cite an outside standard or tool. S3 and G2 rest on the owner's words alone.

OSPS IDs name requirements of the OpenSSF security baseline. A removed ID is not used again.

### Files and instructions

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| F1 | One rule file, AGENTS.md, and CLAUDE.md is one line pointing to it. | report | The AGENTS.md convention, which Codex and Copilot read; agentready tier 1 | codeworthy reads the files |
| F2 | The rule file stays within its budget, every path it names exists, and the standard's own block matches word for word. | report | [The article](https://blog.kunchenguid.com/p/your-agentsmd-is-a-neural-net); agentready: keep it concise and link out | codeworthy counts words and paths |
| F3 | removed: The rule file is trained from real sessions, and the report shows the last pass. | - | removed by the owner | backpass is not asked of a project |
| F4 | The README says what the project is and gives the first command. Every path it names exists. | report | agentready tier 1, README structure; OSPS-DO-01.01 | codeworthy reads the file |
| F5 | The project's vision is written with the vision skill, and the owner approved it. | report | The owner's ruling; kunchenguid/vision; spec-kit's constitution file | the vision skill, which codeworthy installs |
| F6 | A public project has a licence file and a security contact. | report | OSPS-LE-03.01 and OSPS-VM-02.01, level 1; Scorecard License and Security-Policy | codeworthy reads the files |
| F7 | The rule file names the setup command, the gate and one fast check for a single file. | report | agentready tier 1, single-file verification; exadel's areas 2 and 10 | codeworthy reads the rule file |
| F8 | The project keeps a decision log. Each record has a date and a status, and a replaced record names the one that replaces it. | report | The answer to question 19; agentready: architecture decision records; Michael Nygard, 2011 | codeworthy reads the records |

### Tests

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| T1 | Tests run in the gate with one command. | gate | OSPS-QA-06.01, level 2; agentready tier 1; Scorecard CI-Tests | the project's own test runner |
| T2 | No focus marker, and no skip without a condition and a reason. Skips on a condition are counted. | gate | eslint-plugin-jest and Playwright refuse focus markers; the idea refuses skips; the answer to question 8 | the runner's own skip count, and a lint rule where one exists |
| T3 | No retry setting in any test tool. | gate | The idea; Google: tests lose value near 1% flakiness. Stricter than Playwright's starter | codeworthy searches the settings |
| T4 | Every test asserts, none sleeps a fixed time, and unit tests start no program. | gate | eslint-plugin-jest expect-expect; Playwright no-wait-for-timeout; Google's small tests | the lint plugin in JavaScript, codeworthy's search elsewhere |
| T5 | Unit tests run apart from integration tests, in under 60 seconds. | report | Bazel's short timeout of 60 seconds; Google's test sizes | codeworthy reads the unit command and its time |
| T6 | removed: The whole suite runs nightly on the main branch. | - | removed by the owner | no rule asks for a nightly run on main |
| T7 | removed: A test picker runs only the tests a change reaches. | - | dropped in the outside look | no outside standard asks for it, and each ecosystem's own picker follows imports where codeworthy matched names |
| T8 | Mutation testing runs on changed code, on demand. | report | The owner's answer; cargo-mutants --in-diff; Stryker's incremental mode | cargo-mutants, mutmut, muter, gremlins |
| T9 | The rule file names each test layer the project has, with one command each. | report | The owner's answer; The Practical Test Pyramid's layers; Google's test sizes | codeworthy reads the rule file and runs each command |
| T10 | Each project has at least one functional test through its real surface. | report | The owner's answer; the pyramid's end-to-end layer | codeworthy runs the functional command and counts its tests |
| T12 | A fix that changes code also changes a test. One that does not is listed. | report | OpenSSF's silver badge asks it for at least 50% of fixed bugs; the owner's test rules | codeworthy reads the change |

### Coverage

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| C1 | The full test run writes a coverage file. | report | agentready tier 1, test execution and coverage | each language's coverage tool |
| C2 | A change is refused when under 95% of its changed lines are covered. 100% is printed as the target. A line no test should cover carries a marker with a reason, and is counted. | gate | The owner's answer; diff_cover's fail-under; SonarQube: 80% on new code; Google: 90% per commit | diff_cover's method on each tool's coverage file |
| C3 | Whole-project coverage is printed and may not fall. | report | Google's project bands of 60, 75 and 90% | codeworthy compares two numbers |

### Lint, format and types

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| L1 | A format check for each language. | gate | Each language's own formatter; hk and megalinter run the same ones | the formatter |
| L2 | A linter for each language. Today's findings are listed and new ones refused. | gate | SonarQube: no new issues; PHPStan's baseline file; ESLint's suppressions file | the linter, and its own list where it has one |
| L3 | A type check step where the language has one. | gate | agentready's heaviest attribute, at 8% | the compiler, or mypy, pyright or ty |
| L4 | Markers that silence a check are counted, and every setting looser than the standard is listed. | report | agentready: at most 5 per 1,000 lines | codeworthy counts them |

### Code limits

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| M1 | No code file over 1,000 lines, with a warning from 500. | gate | The idea; pylint's default of 1,000; SwiftLint errors at 1,000; agentready: no file over 1,000 | codeworthy counts lines |
| M2 | Function length is held by the linter's own rule. | gate | The idea; clippy, ruff, SwiftLint and golangci-lint each ship one | the linter |

### Secrets

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| S1 | No secret in a commit: one dedicated scanner in the gate, and .env files ignored. | gate | OSPS-BR-07.01, level 1; gitleaks ships 222 rules; the answer to question 10 | betterleaks or gitleaks, and GitHub's push protection on public projects |
| S2 | An agent is refused reading secret files or putting a secret on a command line. | guard | The idea; cc-safety-net; exadel caps its guardrail score on an unguarded secret file | the guard |
| S3 | Secrets live in a named store, never in the project. | report | The idea: no secrets stored | codeworthy reads a line in the profile, so it prints as stated |

### Security scans

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| X1 | Dependencies are audited for known vulnerabilities when a lockfile changes and when the report runs. | report | Scorecard Vulnerabilities, high risk; SonarQube's gate for agent-written code | osv-scanner, chosen earlier |
| X2 | Workflow files are linted for unsafe patterns. | report | OSPS-BR-01.01, level 1; Scorecard Dangerous-Workflow, critical | zizmor, chosen earlier |
| X3 | The lockfile is committed, install scripts are listed, and a new version waits one day. | report | OSPS-QA-02.01, level 1; agentready tier 1; pnpm's default of one day | codeworthy reads the files and settings |
| X4 | No built binary is committed. | gate | OSPS-QA-05.01, level 1; Scorecard Binary-Artifacts, high risk | codeworthy checks added files |
| X5 | The host protects the main branch: no force push, no deletion, and one required check on a branch that holds all of main, where the plan allows. | report | OSPS-AC-03.01, level 1; Scorecard Branch-Protection, tiers 1 and 3; the TLA+ model | the host's own rules, read with a sign-in |

### Agent guard

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| G1 | One guard for every agent refuses hook skips, force pushes, destructive commands and secret reads. | guard | cc-safety-net guards 16 agent programs; agentready: agent hooks always run | cc-safety-net where installed, plus codeworthy's own rules |
| G2 | Each project sets who may commit and push: the agent through the gate, or only a person. | guard | The owner's rule for work projects | the guard |

### Gate and proof

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| W1 | One gate command, and a push needs proof for its exact tree. Where main and the change set a check differently, the stricter setting counts. | gate | OSPS-QA-03.01, level 2; git-branchless keys its results by tree; an earlier choice of the default branch; the TLA+ model | codeworthy |
| W2 | Each project names where its proof lives: a check the host requires, or this computer. With this computer, the report lists the ways round it. | report | Git's own FAQ; agentready: CI is the one check that can't be skipped | the host's required check, or codeworthy's record |
| W3 | removed: Every path the README and the architecture document name exists. | - | dropped in the outside look | folded into F2 and F4 |

### How the agent works

| ID | Control | Held by | Backed by | Done by |
|---|---|---|---|---|
| A1 | A failing test comes before the code. | guide | superpowers; spec-kit's Article III | words in the skill |
| A2 | Evidence comes before a claim that work is done. | guide | superpowers: no completion claims without fresh evidence | words in the skill |
| A3 | A root cause comes before a fix. | guide | superpowers: no fixes without root cause investigation | words in the skill |
| A4 | A lesson becomes a lint step or a test before it becomes a written rule. | guide | compound-engineering's ce-compound: the cheapest durable form first | words in the skill |

## The eight kinds of check the owner asked about

The owner answered question 11 on Dec 15: test layers a project declares (T9) and one functional test (T10) join the standard. Contract tests as a requirement, host code scanning and a policy engine stay out.

| Kind | What popular, credible sources say | In the standard today | Outcome |
|---|---|---|---|
| Format check | Each language ships a formatter with a check mode. hk and megalinter run the same ones. | in: L1, a gate. | Nothing to add. |
| Type check | agentready weighs type annotations highest of its 30 attributes, at 8%. | in: L3, a gate where the language has one. | Nothing to add. |
| Static analysis | clippy, ruff, golangci-lint, SwiftLint and shellcheck find bugs without running code. Scorecard rates security static analysis medium. OpenSSF's baseline asks for it at level 3. | in: L2, a gate on new findings. | L2 names each linter's security rules, such as ruff's S group. The host's scanner stays out, as the owner answered. |
| Component tests | The Practical Test Pyramid says test names are not settled. One team's component test is another's integration test. Google names sizes by what a test may touch. | in: T9, a declared layer. | Joined on the owner's answer. It runs beside the unit tests while it stays in memory. |
| Policy validation | conftest (3,319 stars) and checkov (9,225) test configuration and infrastructure files against a written policy. | half in: codeworthy's own check is policy validation for a repository. zizmor (X2) does it for workflows. | No policy engine, as the owner answered. |
| Integration tests | Google suggests about 80% unit tests, 15% integration tests and 5% end-to-end tests. | in: T5 and T9. | Joined on the owner's answer, as a declared layer. |
| Contract tests | Pact tests an interface from its consumer's side. buf (11,563 stars), oasdiff and cargo-semver-checks refuse a breaking change to a published interface. | half in: T9, where a project declares one. | None is required, as the owner answered. |
| Functional tests | The pyramid asks for very few tests that run the product from end to end. They are the slowest and the first to flake. | in: T9 and T10. | Joined on the owner's answer: a declared layer, and at least one for each project. |

The gate runs the cheapest check first and stops at the first failure: 1 static checks (format L1, linter L2, type check L3, limits and secrets), 2 small tests (unit and component, with coverage of the change), 3 medium tests (integration and contract, while they cannot flake). Functional tests, mutation testing and the scans stay outside the gate.
Layers are declared, not detected: the project names each layer in the rule file with one command, and codeworthy checks that the command runs, counts its tests and times it.

## Kinds of test

26 kinds were sorted: 9 in the standard already, 2 join every project, 7 join only where a project has the thing they test, 8 stay out.

In already: unit, component, integration, contract, where declared, functional, coverage of the change, mutation, on demand, static analysis, known-fault scans. Contract tests stay optional, as answered in question 11. Mutation testing stays on demand, as answered in question 7.

| Kind | Who asks for it | Which project | How it is held |
|---|---|---|---|
| A test with each fix | OpenSSF's silver badge requires tests for at least 50% of the bugs fixed in the last six months. The owner's test rules ask for one too. | Every project | T12, new. A fix that changes code and no test is listed. Today's baseline passes: 26 of its 26 fixes changed a test file. |
| The gate on the merged result | GitHub's documents: checks "may fail after you merge your branch if there are incompatible changes with the base branch". The [model](prototype/model/README.md) found the same. | Every project | X5, changed. A branch must hold all of main before it merges. |
| Fuzz and property tests | Scorecard rates missing fuzzing a medium risk. Go has fuzzing built in, and Hypothesis does it for Python. | One that reads outside input | T9, as a declared layer. |
| Race and memory checks | OpenSSF's silver badge requires a dynamic check for languages without memory safety. Go's race detector is one flag. | Go with goroutines, or unsafe Rust | T9, as a flag on the test command. |
| Data from the last release | No source read for this requires it. It is the proposer's addition. | One that keeps users' data | T9. One test opens a file the last release saved. |
| Starting what ships | Google calls it a deployment configuration test: if the real thing starts, the test passes. | One that ships an app or a package | T10 covers it when the functional test runs the built product. |
| Each promised system | Google lists browser and device testing. | One that promises more than one system | T9, run on each system by the host. |
| A stated speed limit | Google lists performance, load and stress testing. | One that states a limit | T9. With no stated limit there is nothing to fail. |
| Random test order | Google: a test should assume little about the order tests run in. Go has a flag for it, off by default. | One whose runner offers it | T9, as a flag. Rust already runs tests in parallel. |

Stays out: exploratory testing, user acceptance, user studies, canaries and probers, failure drills, A/B traffic comparison, MC/DC coverage, crash and memory faults. These stay out. Most need people, real users or live traffic, so a program has nothing to pass or fail. The last two are SQLite's: its test code is 590 times the size of its product code.

## Rules and program jobs

The list of controls is not what made the idea large. The program's own jobs were.

The 37 controls fold into 16 rules. T8, mutation testing, becomes a command in the skill, because it has no pass or fail. The owner chose which rules come first, in question 14.

| Rule | What it says | Controls inside | Held by | Moment |
|---|---|---|---|---|
| Rule file | One short rule file names every command and holds the standard's block unchanged. | F1 F2 F7 S3 | report | first |
| Tests run | Each test layer has one command, and the gate runs those that cannot fail on their own. | T1 T5 T9 T10 | gate | first |
| Honest tests | No focus marker, no bare skip and no retry. | T2 T3 T4 | gate | first |
| Fixes bring tests | A fix that changes code and no test is listed. | T12 | report | first |
| Coverage | 95% of the changed lines are covered. | C1 C2 C3 | gate | first |
| Format | Each language's formatter finds nothing. | L1 | gate | first |
| Lint | No new finding on a changed line, function length included. | L2 M2 | gate | first |
| Types | The type check passes where the language has one. | L3 | gate | first |
| Files | No code file over 1,000 lines, a warning from 500, and no built binary. | M1 X4 | gate | first |
| Secrets | One dedicated scanner finds no secret. | S1 | gate | first |
| Proven merge | The gate passed on a branch that holds all of main, under the stricter of both settings. | W1 W2 X5 | gate | first |
| Exceptions | Skips, silenced checks, deleted tests, looser settings and unproven claims are listed. | L4 | report | first |
| Documents | README, vision, a decision log, and a licence and security contact on a public project. | F4 F5 F6 F8 | report | later |
| Dependencies | Known vulnerabilities, the lockfile and install scripts. | X1 X3 | report | later |
| Workflows | Workflow files are linted for unsafe patterns. | X2 | report | later |
| Agent guard | One guard refuses secret reads, hook skips and destructive commands. | S2 G1 G2 | guard | later |

The program's own jobs, 12 in the full design and 6 in the first version the owner chose:

| Job | First version | Why it goes or waits |
|---|---|---|
| Run each pinned tool, and sort its result into pass, fail, does not apply, not run or stated | yes |  |
| Check each tool against its pin | yes |  |
| Read the project's own files: the rule file, its paths, file sizes, and the settings here and on main | yes |  |
| Judge only the changed lines, for coverage and for lint findings | yes |  |
| Read the change for skip markers, silenced checks, deleted tests and fixes with no test | yes |  |
| Print the report and the hand-over | yes |  |
| Keep lists of old findings for tools that have none | no | Cut. Judging only the changed lines does the same job, and coverage needs that code anyway. |
| Compare whole-project coverage with main | no | Cut. It mostly catches a deleted test, so the report lists deleted tests instead. |
| Write files with a command named apply | no | Cut. The [model](prototype/model/README.md) shows the loop ends whoever writes, so the agent can write and the program can only check. |
| Store a proof of each passed gate | no | Waits for the first private project, as chosen in question 16. A public project does not need it. |
| Hold guard rules of its own | no | Waits. One rule of its own joins with the first private project: no push without a proof. cc-safety-net refuses the rest already. |
| Load the owner's pack | no | Waits. The owner chose plug-ins in question 17, so this becomes the largest job: it loads code, and keeps a form stable for it. |

Challenged and kept:

- The program itself. Settings files and a skill alone cannot print the same verdict twice, or say that a check did not run.
- The 95% gate on changed lines. It needs one way out, because the owner's test rules say "Never write a test only to cover a line". Such a line carries a marker with a reason, and the report counts it.
- Exact tool pins. The model shows the same trouble for tools as for the standard: two versions give two answers.
- The four lines on how an agent works. They cost four sentences.

T7 and W3 were dropped after the [outside look](research.md). Either can come back.

## Why T2 reads as it does

The first cut read "No test is skipped or focused. Today's are listed, and the list may only shrink." Its six faults:

1. It treats two faults as one. A focus marker silently drops every other test, and is always a mistake in a commit. A skip is often honest.
2. Honest skips exist. A test for one platform must skip on another. A test that needs a simulator must skip where none runs.
3. A search cannot see a skip decided at run time. pytest.skip inside a function, t.Skip in a helper and XCTSkip in a setup step all hide from it.
4. Refusing every skip rewards worse moves. An agent can delete the test, comment it out or empty its checks. No skip search sees any of those.
5. The list has a cost. A list keyed by file and line breaks on every edit above it. Each platform test also stays a listed exception for good.
6. It is stricter than every tool read for this. eslint-plugin-jest and Playwright's lint set refuse focus markers and only report skips.

What holds up: refusing focus markers, and a list that may only shrink, which PHPStan and ESLint also use. Each of the five test runners also reports its skips at run time. So the count can come from the run and not from a search.

Revised T2: no focus marker, and no skip without a condition and a reason. Skips on a condition are counted, and the hand-over forbids deleting or emptying a test. The owner chose this form in question 8.

## Two points the model settled

The owner was told and may disagree.

- A project may loosen a setting, and the report lists each looser setting as a gap. It counts only after it has merged, because main's stricter setting still judges the change that lowers it.
- A project answers to the version of the standard it names. With a version per computer, the fix loop never ends.
