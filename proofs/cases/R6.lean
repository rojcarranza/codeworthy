import Rules.R6
/-
One case a line:
  verdict <status>...   done or not-done, then the rules met and the rules that applied
  rules <checks>...     the same for rules with these checks, split by `,` within a rule
-/
open Judge

def status : String → IO Status
  | "pass" => pure .pass
  | "fail" => pure .fail
  | "does-not-apply" => pure .doesNotApply
  | "not-run" => pure .notRun
  | "stated" => pure .stated
  | word => throw <| IO.userError s!"no status is named {word}"

/-- The checks of one rule. `-` is a rule with none. -/
def checks (word : String) : IO (List Status) :=
  if word = "-" then pure [] else (word.splitOn ",").mapM status

def verdict (results : List Status) : String :=
  let (met, of) := score results
  s!"{if done results then "done" else "not-done"} {met} {of}"

def answer (line : String) : IO String := do
  match (line.splitOn " ").filter (· ≠ "") with
  | "verdict" :: words => return verdict (← words.mapM status)
  | "rules" :: words => return verdict ((← words.mapM checks).map ruleStatus)
  | _ => throw <| IO.userError s!"no case reads {line}"

partial def main : IO Unit := do
  let line ← (← IO.getStdin).getLine
  if line.isEmpty then return
  IO.println (← answer line.trimAscii.toString)
  main
