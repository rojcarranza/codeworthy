/-
A copy of the judging functions in `crates/core/src/lib.rs`, on which R1, R2, R5, R6, R8 and R9 are proved.
Change both together. The cases in `proofs/cases/` run through both and must agree.
-/
namespace Judge

inductive Status where
  | pass
  | fail
  | doesNotApply
  | notRun
  | stated
  deriving DecidableEq

inductive ToolRun where
  | clean
  | findings
  | unavailable
  deriving DecidableEq

inductive Pin where
  | matches
  | differs
  | absent
  deriving DecidableEq

def pinState (sources : List (List String)) (found : Option String) : Pin :=
  if sources.isEmpty then .absent
  else if sources.all (fun source => found.any (fun f => source.contains f)) then .matches
  else .differs

inductive Language where
  | rust
  | shell
  deriving DecidableEq

structure File where
  path : String
  /-- The program that a `#!` first line names. -/
  program : Option String
  deriving DecidableEq

def isRust (path : String) : Bool := path.endsWith ".rs"

def isShell (file : File) : Bool :=
  [".sh", ".bash", ".bats", ".ksh"].any (file.path.endsWith ·) ||
    file.program.any (["sh", "ash", "bash", "bats", "dash", "ksh"].contains ·)

def Language.holds : Language → File → Bool
  | .rust, file => isRust file.path
  | .shell, file => isShell file

def toolStatus (language : Language) (tracked : List File) (pin : Pin) (run : Option ToolRun) :
    Status :=
  if tracked.any language.holds then
    if pin = .matches then
      match run with
      | some .clean => .pass
      | some .findings => .fail
      | some .unavailable => .notRun
      | none => .notRun
    else .notRun
  else .doesNotApply

/-- One tool's run under the change's own settings and under main's. -/
def stricter (own mains : Option ToolRun) : Option ToolRun :=
  match own, mains with
  | some .findings, _ => some .findings
  | _, some .findings => some .findings
  | some .clean, run => run
  | run, _ => run

structure Finding where
  check : String
  file : String
  line : String
  deriving DecidableEq

def newFindings : List Finding → List Finding → List Finding
  | [], _ => []
  | finding :: rest, main =>
    if finding ∈ main then newFindings rest (main.erase finding)
    else finding :: newFindings rest main

def lintRun (change main : Option (List Finding)) : Option ToolRun :=
  match change, main with
  | some change, some main =>
    if (newFindings change main).isEmpty then some .clean else some .findings
  | _, _ => none

def lintStatus (language : Language) (tracked : List File) (pin : Pin)
    (own mains main : Option (List Finding)) : Status :=
  toolStatus language tracked pin (stricter (lintRun own main) (lintRun mains main))

/-- The result of a rule that several checks judge. -/
def ruleStatus (checks : List Status) : Status :=
  if .fail ∈ checks then .fail
  else if .notRun ∈ checks then .notRun
  else if .stated ∈ checks then .stated
  else if .pass ∈ checks then .pass
  else if .doesNotApply ∈ checks then .doesNotApply
  else .notRun

def blockStart : String := "<!-- dod:standard start -->"
def blockEnd : String := "<!-- dod:standard end -->"

inductive Mark where
  | start
  | stop
  | broken
  deriving DecidableEq

def mark (line : String) : Option Mark :=
  if line = blockStart then some .start
  else if line = blockEnd then some .stop
  else if line.toLower.contains "dod:standard" then some .broken
  else none

inductive Block where
  | marked
  | absent
  | broken
  deriving DecidableEq

def blockState (lines : List String) : Block :=
  match lines.filterMap mark with
  | [] => .absent
  | [.start, .stop] => .marked
  | _ => .broken

def ruleFileStatus : Option Block → Status
  | some .marked => .pass
  | some .absent => .pass
  | some .broken => .notRun
  | none => .notRun

def passing : Status → Bool
  | .pass => true
  | .doesNotApply => true
  | .fail => false
  | .notRun => false
  | .stated => false

def done (results : List Status) : Bool := results.all passing

/-- The rules met, out of the rules that apply. -/
def score (results : List Status) : Nat × Nat :=
  (results.countP (· == .pass), results.countP (· != .doesNotApply))

def exitCode (results : List Status) : Nat :=
  if done results then 0 else 1

end Judge
