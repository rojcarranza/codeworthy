import Rules.R6
/-
One case a line:
  verdict <status>...   done or not-done, then the rules met and the rules that applied
-/
open Judge

def status : String → IO Status
  | "pass" => pure .pass
  | "fail" => pure .fail
  | "does-not-apply" => pure .doesNotApply
  | "not-run" => pure .notRun
  | "stated" => pure .stated
  | word => throw <| IO.userError s!"no status is named {word}"

def answer (line : String) : IO String := do
  match (line.splitOn " ").filter (· ≠ "") with
  | "verdict" :: words =>
    let results ← words.mapM status
    let (met, of) := score results
    return s!"{if done results then "done" else "not-done"} {met} {of}"
  | _ => throw <| IO.userError s!"no case reads {line}"

partial def main : IO Unit := do
  let line ← (← IO.getStdin).getLine
  if line.isEmpty then return
  IO.println (← answer line.trimAscii.toString)
  main
