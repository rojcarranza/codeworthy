/-
A copy of the judging functions in `crates/core/src/lib.rs`, on which R1 and R9 are proved.
Change both together. The cases in `proofs/cases/` run through both and must agree.
-/
namespace Judge

inductive Status where
  | pass
  | fail
  | doesNotApply
  | notRun
  deriving DecidableEq

inductive ToolRun where
  | clean
  | findings
  | unavailable
  deriving DecidableEq

def isRust (path : String) : Bool := path.endsWith ".rs"

def formatStatus (tracked : List String) (run : Option ToolRun) : Status :=
  if tracked.any isRust then
    match run with
    | some .clean => .pass
    | some .findings => .fail
    | some .unavailable => .notRun
    | none => .notRun
  else .doesNotApply

def passing : Status → Bool
  | .pass => true
  | .doesNotApply => true
  | .fail => false
  | .notRun => false

def exitCode (results : List Status) : Nat :=
  if results.all passing then 0 else 1

end Judge
