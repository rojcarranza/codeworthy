import Rules.R9
/-
One case a line: <pin> <run> <path>..., answered with the format result for these tracked files.
-/
open Judge

def name : Status → String
  | .pass => "pass"
  | .fail => "fail"
  | .doesNotApply => "does-not-apply"
  | .notRun => "not-run"
  | .stated => "stated"

def started : String → IO (Option ToolRun)
  | "not-started" => pure none
  | "clean" => pure (some .clean)
  | "findings" => pure (some .findings)
  | "unavailable" => pure (some .unavailable)
  | word => throw <| IO.userError s!"no run is named {word}"

def pin : String → IO Pin
  | "matches" => pure .matches
  | "differs" => pure .differs
  | "absent" => pure .absent
  | word => throw <| IO.userError s!"no pin state is named {word}"

def answer (line : String) : IO String := do
  match (line.splitOn " ").filter (· ≠ "") with
  | state :: run :: tracked =>
    return name (formatStatus tracked (← pin state) (← started run))
  | _ => throw <| IO.userError s!"no case reads {line}"

partial def main : IO Unit := do
  let line ← (← IO.getStdin).getLine
  if line.isEmpty then return
  IO.println (← answer line.trimAscii.toString)
  main
