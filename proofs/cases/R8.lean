import Rules.R8
/-
One case a line, its fields split by " ; ":
  <status> ; <line> ; <line>...   a rule file with these lines, beside a check with this result
  <status> ; unread               a rule file that could not be read
The answer names the block's state, the rule file's result and the exit code for both results.
-/
open Judge

def status : String → IO Status
  | "pass" => pure .pass
  | "fail" => pure .fail
  | "does-not-apply" => pure .doesNotApply
  | "not-run" => pure .notRun
  | word => throw <| IO.userError s!"no status is named {word}"

def name : Status → String
  | .pass => "pass"
  | .fail => "fail"
  | .doesNotApply => "does-not-apply"
  | .notRun => "not-run"
  | .stated => "stated"

def blockName : Option Block → String
  | some .marked => "marked"
  | some .absent => "absent"
  | some .broken => "broken"
  | none => "unread"

def answer (line : String) : IO String := do
  match line.splitOn " ; " with
  | first :: lines =>
    let block := if lines = ["unread"] then none else some (blockState lines)
    let own := ruleFileStatus block
    return s!"{blockName block} {name own} {exitCode [own, ← status first]}"
  | [] => throw <| IO.userError s!"no case reads {line}"

partial def main : IO Unit := do
  let line ← (← IO.getStdin).getLine
  if line.isEmpty then return
  IO.println (← answer line.trimAscii.toString)
  main
