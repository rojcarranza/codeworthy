# TLA+ model of dod's logic

Status: draft

This is a spike on the idea, not product code.
It asks three things before anything is built.

- [Gate.tla](Gate.tla): does main always pass the gate? Two changes, one fault, one version step.
- [Loop.tla](Loop.tla): does "report, fix, report again" end, and is a clean report true? Two computers, one project.
- [Settings.tla](Settings.tla): whose settings judge a change, its own, main's or both?

## Results

Checked on Dec 16, 2026 with TLC 2.19, from tla2tools 1.7.4: 24 setups and 5 control runs.
A run named W or C is a control run and must fail.
Run names such as C2, S1, G1 and L1 are names of model runs. They are not the control IDs of [standard.md](../../standard.md).
A W run shows that the setups that hold do reach a main with both changes in it.
A C run shows that a setting does get loosened, or tightened.
A run that fails stops at the first broken promise, so its number of states is smaller than the whole and can differ from one run to the next.

## What changed in the design

- Where main and a change set a check differently, the stricter setting counts. A stored proof names main's settings too.
- A branch must hold all of main before it merges.
- The standard's block in the rule file matches word for word.
- Every setting looser than the standard is listed. **Dec 22, 2026:** the owner fixed the coverage floor at 95%, and no setting lowers it. [Loop.tla](Loop.tla) uses a lowered floor as its loosened setting, so runs L6 to L8 now stand for any other setting a project may loosen. The model was not changed.
- Each project names its version of the standard. **Changed Dec 21, 2026:** the owner chose that every project answers to the latest version instead. The model was not run again for this, so how every computer agrees on the latest version is open, as [standard.md](../../standard.md) marks.
- The proof and the push guard are optional on a public project, where the host's check does that job.

## What the model does not show

- It checks the logic, not a program. No program exists yet.
- It covers two changes, one fault, one version step, two settings and two computers. Larger cases are not proven.
- A new tool pin or version of the standard counts at once and is listed. Running two versions of each tool would double the work.
- It assumes the gate itself is right, and that no test fails at random.
- It assumes nobody uses an owner's right to skip a merge rule.
- With no host check, something must still enforce the up-to-date rule.

## Settings of each run

Each run is one TLC configuration: `SPECIFICATION Spec`, the constants in the row and the promise it checks.
Run it with deadlock checking off (`-deadlock`), because a run that has nothing left to do is expected.
Constants whose value is a word are written in quotes, such as `Host = "none"`.

### Gate.tla

Every G run checks `INVARIANT MainPasses`.

| Run | Host | UpToDate | Guard | VersionIn | Result | Distinct states | What it shows |
|---|---|---|---|---|---|---|---|
| G1 | none | FALSE | FALSE | project | fails | 165 | This computer's gate, with no guard: someone skips the hook, and a fault reaches main |
| G2 | none | FALSE | TRUE | project | fails | 6,083 | A guard and a proof for the exact files: two changes pass alone and break main together |
| G3 | none | TRUE | TRUE | project | holds | 102,664 | The same, and a branch must hold all of main: main always passes |
| G4 | none | TRUE | FALSE | project | fails | 219 | The same without the guard: a fault reaches main |
| G5 | head | FALSE | FALSE | project | fails | 18,294 | The host checks each branch: two changes break main together |
| G6 | head | TRUE | FALSE | project | holds | 853,904 | The host checks each branch, which holds all of main: main always passes, with no guard or proof |
| G7 | merged | FALSE | FALSE | project | holds | 853,904 | The host checks the merged result, as a merge queue does: main always passes |
| G8 | merged | FALSE | FALSE | computer | fails | 18 | A version per computer: one computer upgrades and refuses main |
| G9 | none | TRUE | TRUE | computer | fails | 17 | The same with a local gate |

W3, W6 and W7 use the settings of G3, G6 and G7 with `INVARIANT NeverBothMerged`, and must fail.

### Loop.tla

| Run | BlockOwned | VersionIn | Loosen | Writer | Checks | Result | What it shows |
|---|---|---|---|---|---|---|---|
| L1 | FALSE | project | owner | program | PROPERTY Ends | fails | The agent trims the standard's block to fit the word budget, and the next run puts it back |
| L2 | FALSE | project | owner | agent | PROPERTY Ends | fails | The same when the agent writes the block |
| L3 | TRUE | computer | owner | program | PROPERTY Ends | fails | Two computers with their own versions keep rewriting the block |
| L4 | TRUE | project | owner | program | PROPERTY Ends, INVARIANT Honest | holds | The block is fixed and the project names its version: the loop ends |
| L5 | TRUE | project | owner | agent | PROPERTY Ends, INVARIANT Honest | holds | The same when the agent writes the block |
| L6 | TRUE | project | agent | program | INVARIANT Honest | fails | The agent lowers a setting, and a clean report hides untested code |
| L7 | TRUE | project | listed | program | INVARIANT Honest | holds | A lowered setting is listed as a gap: a clean report is true |
| L8 | TRUE | project | listed | agent | PROPERTY Ends, INVARIANT Honest | holds | The same when the agent writes the block, and the loop ends |

### Settings.tla

Each check is an `INVARIANT`.

| Run | JudgeBy | ProofHolds | UpToDate | Checks | Result | What it shows |
|---|---|---|---|---|---|---|
| S1 | own | tree+settings | TRUE | MainPasses | holds | The change's own settings judge it: main passes under its own settings, and S2 shows what that misses |
| S2 | own | tree+settings | TRUE | NoneSlipped | fails | A change lowers a setting and brings the code that needs it |
| S3 | main | tree+settings | TRUE | MainPasses | fails | main's settings judge it: a stricter setting passes under the old one |
| S4 | main | tree+settings | TRUE | NoneSlipped | holds | Nothing main refused lands |
| S5 | both | tree | TRUE | NoneSlipped | fails | A proof that names only the files lets an old pass in |
| S6 | both | tree+settings | FALSE | NoneSlipped | fails | A branch without all of main is judged by settings main no longer has |
| S7 | both | tree+settings | TRUE | MainPasses, NoneSlipped | holds | Both settings, a proof that names them and a branch that holds all of main |
| C1 | both | tree+settings | TRUE | NeverLoosened | fails | Control run: a setting does get loosened |
| C2 | both | tree+settings | TRUE | NeverTightened | fails | Control run: a setting does get tightened |
