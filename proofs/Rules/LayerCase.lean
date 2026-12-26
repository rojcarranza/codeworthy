import Rules.Judge

/-
Reads the cases about test layers, which R1, R2, R9 and R13 share. No proof rests on it.
  layer <layer> <code> <pin> <tests> <main's> <change's> <command>...
    <code> has one letter for each tracked file: `c` for code and `n` for none, or `-` for no file
    <tests> is `?` for no report, `-` for a report of none, or tests split by `,`: `p` or `f`, and
    then the inputs tried
    <main's> is `?` for not known, `-` for none, or names split by `,`
    <change's> is `-` for none, or <layer>:<name> split by `,`
  stage <status>...   the tests of the static layer, written as above
  prop <held>   the test that `dod prop` makes of its runs, written as above. <held> has one letter
    for each generated input: `h` for one it held for and `f` for one it failed on, or `-` for none
-/
namespace LayerCase
open Judge

def status : String → IO Status
  | "pass" => pure .pass
  | "fail" => pure .fail
  | "does-not-apply" => pure .doesNotApply
  | "not-run" => pure .notRun
  | "stated" => pure .stated
  | word => throw <| IO.userError s!"no status is named {word}"

def name : Status → String
  | .pass => "pass"
  | .fail => "fail"
  | .doesNotApply => "does-not-apply"
  | .notRun => "not-run"
  | .stated => "stated"

def pin : String → IO Pin
  | "matches" => pure .matches
  | "differs" => pure .differs
  | "absent" => pure .absent
  | word => throw <| IO.userError s!"no pin state is named {word}"

def layer : String → IO Layer
  | "static" => pure .static
  | "unit" => pure .unit
  | "integration" => pure .integration
  | "property" => pure .property
  | "end-to-end" => pure .endToEnd
  | "model" => pure .model
  | word => throw <| IO.userError s!"no layer is named {word}"

/-- `-` is an empty list, and the others are split by `,`. -/
def list (word : String) (read : String → IO α) : IO (List α) :=
  if word = "-" then pure [] else (word.splitOn ",").mapM read

/-- `?` is what nobody knows. -/
def known (word : String) (read : String → IO α) : IO (Option (List α)) :=
  if word = "?" then pure none else some <$> list word read

def test (word : String) : IO Test := do
  let some cases := (word.drop 1).toNat? | throw <| IO.userError s!"no test reads {word}"
  if word.startsWith "p" then return { passed := true, cases }
  if word.startsWith "f" then return { passed := false, cases }
  throw <| IO.userError s!"no test reads {word}"

def entry (word : String) : IO (Layer × String) := do
  let [inLayer, named] := word.splitOn ":" | throw <| IO.userError s!"no entry reads {word}"
  return (← layer inLayer, named)

def code (word : String) : List Bool := if word = "-" then [] else word.toList.map (· == 'c')

def tests : Option (List Test) → String
  | none => "?"
  | some [] => "-"
  | some tests =>
    ",".intercalate (tests.map fun test => s!"{if test.passed then "p" else "f"}{test.cases}")

/-- The answer to a case that starts with one of the three words above. -/
def answer : List String → IO (Option String)
  | "layer" :: inLayer :: files :: state :: ran :: mains :: change :: command => do
    let facts : LayerFacts := {
      layer := ← layer inLayer, command, pin := ← pin state, tests := ← known ran test,
      mains := ← known mains pure, change := ← list change entry }
    let result := layerStatus (code files) facts
    return some s!"{name result} {exitCode [result]}"
  | ["prop", held] =>
    let held := if held = "-" then [] else held.toList.map (· == 'h')
    return some (tests (some [propTest held]))
  | "stage" :: results => return some (tests (stageTests (← results.mapM status)))
  | _ => return none

end LayerCase
