/-
A copy of the judging functions in `crates/core/src/lib.rs`, on which R1, R6 and R9 are proved.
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

def isRust (path : String) : Bool := path.endsWith ".rs"

def formatStatus (tracked : List String) (pin : Pin) (run : Option ToolRun) : Status :=
  if tracked.any isRust then
    if pin = .matches then
      match run with
      | some .clean => .pass
      | some .findings => .fail
      | some .unavailable => .notRun
      | none => .notRun
    else .notRun
  else .doesNotApply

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
