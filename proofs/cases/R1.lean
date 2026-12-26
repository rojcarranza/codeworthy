import Rules.R1
/-
One case a line:
  gate <status>...            the exit code for these results
  tool <pin> <run> <path>...  the result of Format or Types for these tracked files
  lint <pin> <own findings> <main's findings> <main> <path>...  the result of Lint
  pin <found> <sources>       how the version found stands against the pin files
A finding is <check>:<file>:<line text>, and a list of them is split by `,`.
-/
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

def finding (word : String) : IO Finding :=
  match word.splitOn ":" with
  | [check, file, line] => pure { check, file, line }
  | _ => throw <| IO.userError s!"no finding reads {word}"

/-- `?` is a side whose findings are not known, and `-` one with none. -/
def findings : String → IO (Option (List Finding))
  | "?" => pure none
  | "-" => pure (some [])
  | word => return some (← (word.splitOn ",").mapM finding)

/-- `-` is no version. -/
def found (word : String) : Option String := if word = "-" then none else some word

/-- `-` is no pin file. Files are split by `,` and the versions of one file by `|`. -/
def sources (word : String) : List (List String) :=
  if word = "-" then [] else (word.splitOn ",").map (·.splitOn "|")

def pinName : Pin → String
  | .matches => "matches"
  | .differs => "differs"
  | .absent => "absent"

def answer (line : String) : IO String := do
  match (line.splitOn " ").filter (· ≠ "") with
  | "gate" :: words => return toString (exitCode (← words.mapM status))
  | "lint" :: state :: own :: mains :: main :: tracked =>
    return name (lintStatus tracked (← pin state) (← findings own) (← findings mains) (← findings main))
  | "tool" :: state :: run :: tracked =>
    return name (toolStatus tracked (← pin state) (← started run))
  | ["pin", version, pins] => return pinName (pinState (sources pins) (found version))
  | _ => throw <| IO.userError s!"no case reads {line}"

partial def main : IO Unit := do
  let line ← (← IO.getStdin).getLine
  if line.isEmpty then return
  IO.println (← answer line.trimAscii.toString)
  main
