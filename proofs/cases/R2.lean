import Rules.R2
/-
One case a line, answered with the result for these tracked files:
  tool <pin> <own run> <main's run> <path>...               one tool under both sides' settings
  lint <pin> <own findings> <main's findings> <main> <path>...  Lint, with <main> found on main
A finding is <check>:<file>:<line text>, and a list of them is split by `,`.
-/
open Judge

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

def started : String → IO (Option ToolRun)
  | "not-started" => pure none
  | "clean" => pure (some .clean)
  | "findings" => pure (some .findings)
  | "unavailable" => pure (some .unavailable)
  | word => throw <| IO.userError s!"no run is named {word}"

def finding (word : String) : IO Finding :=
  match word.splitOn ":" with
  | [check, file, line] => pure { check, file, line }
  | _ => throw <| IO.userError s!"no finding reads {word}"

/-- `?` is a side whose findings are not known, and `-` one with none. -/
def findings : String → IO (Option (List Finding))
  | "?" => pure none
  | "-" => pure (some [])
  | word => return some (← (word.splitOn ",").mapM finding)

def answer (line : String) : IO String := do
  match (line.splitOn " ").filter (· ≠ "") with
  | "tool" :: state :: own :: mains :: tracked =>
    return name (toolStatus tracked (← pin state) (stricter (← started own) (← started mains)))
  | "lint" :: state :: own :: mains :: main :: tracked =>
    return name (lintStatus tracked (← pin state) (← findings own) (← findings mains) (← findings main))
  | _ => throw <| IO.userError s!"no case reads {line}"

partial def main : IO Unit := do
  let line ← (← IO.getStdin).getLine
  if line.isEmpty then return
  IO.println (← answer line.trimAscii.toString)
  main
