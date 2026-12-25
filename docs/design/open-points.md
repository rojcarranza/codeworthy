# The points the product requirements left to the design

Part of [ARCHITECTURE.md](../ARCHITECTURE.md).
One row for each point of section 11 of the [product requirements](../PRD.md), in its order.
"Checks" is [checks.md](checks.md).

| Point | Answer |
|---|---|
| Language and shape | Rust, one program ([decision 0001](../decisions/0001-rust.md)) |
| Adding a language, loading a plug-in | An adapter inside the program. A plug-in, later, is a program of its own that speaks JSON |
| The report's machine form, and how it reaches the pull request | JSON with the fields of section 7 of the design. The workflow writes the job summary and one comment |
| Reading main's copy of a linter's settings | An export of main. The linter runs under both settings (Checks, Format and lint) |
| Where slow tests, end-to-end tests and the model run | The Runs column of the layer table: `gate` or `after merge: <workflow>` |
| Repairing a main that fails the gate | By an ordinary change. Older lint and coverage gaps do not refuse it. Where tests, types or format fail on main, the repair makes them pass |
| kcov or bashcov, betterleaks or gitleaks | bashcov and betterleaks ([decision 0003](../decisions/0003-tools.md)) |
| Property tools, checking property tests, pinning the model checker | proptest for Rust and `dod prop` for Shell, judged by their case count. TLC by version and checksum in `mise.lock` |
| Six program jobs | Seven: asking the host joins them |
| Folder of the decision log | dod accepts `docs/adr/` or `docs/decisions/`. dod itself uses `docs/decisions/` |
| Exclusion marks, code left out of the coverage build, code no build holds | dod marks the executable lines itself (Checks, Coverage) |
| Naming systems and joining their coverage | The `Systems:` line of the rule file, and `dod join` |
| Controls for what was asked for and the release | Checks, those two sections |
| Fuzz, smoke and contract tests | Checks, The three added kinds of test |
| Conditions under which a rule does not apply, and own code | Checks, The 14 rules |
| Counting a Shell function's lines | From `shfmt --to-json` |
| A result that rests only on an agent's line | A release's line about crash reports |
| "Done for the languages checked", and the share of an unjudged language | Checks, Verdict and score |
| dod's own agent guard before the pilot | cc-safety-net, set up in dod's repository |
| Classic branch protection with no sign-in | Reported as not readable, with how to move to a ruleset |
| Agreeing on the latest version | dod asks GitHub for its newest release. An older dod refuses and says to update. Offline it runs, says the check was not made and lists no change to the block ([decision 0004](../decisions/0004-latest-version-and-the-host.md)) |
| Older gap or new, and matching a moved finding | Checks, Format and lint, and Verdict and score |
| Writing an issue and end date, how far ahead, a date moved later | Checks, Exceptions |
| The block's markers, and a rule file with neither | Checks, Rule file |
| A change that only dod's last release refuses | [Decision 0005](../decisions/0005-when-only-the-last-release-refuses.md) |
| The list of the owner's names | A file outside the repository: `~/.config/dod/names` on a computer, a secret of the repository on the host. There the scan is a job of its own, started by `pull_request`, so that GitHub gives a fork's change no list and its scan reads as not run ([decision 0006](../decisions/0006-a-forks-change-gets-no-list-of-names.md)). It reads the change's files as text and runs nothing of them. Missing, the scan reads as not run |
| The tool that plants faults | cargo-mutants, for dod's own code and for SKL-3 |
| Whether a listed item leaves its rule unmet | No |
| The rule file's cap | 8,192 bytes |
| How the vision skill is installed, moving from baseline, Windows, backpass, a private project's branch | After the first version. None is needed to build it |

## Markers in the requirements

Every `[NEEDS CLARIFICATION]` in section 5 and 6 of the requirements is one of the rows above, with three more points:

| Requirement | Answer |
|---|---|
| RUN-4 and CHG-6, the network off | The checks that read the host read as not run |
| SET-6, what the gate prints for a layer after the merge | The result and commit of that workflow's newest run on main |
| OPN-1, how the host's run reads the list without showing it | From the secret. A finding prints the file and line, never the name. A fork's change is given no secret, because each finding would answer a guess |
