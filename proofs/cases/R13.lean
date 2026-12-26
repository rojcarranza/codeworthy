import Rules.R13
import Rules.LayerCase
/-
One case a line, as `Rules/LayerCase.lean` describes them:
  layer <layer> <code> <pin> <tests> <main's> <change's> <command>...  the layer's result, and the
    exit code of a gate that holds it alone
  stage <status>...  the tests of the static layer
  prop <held>  the test that `dod prop` makes of its runs
-/

partial def main : IO Unit := do
  let line ← (← IO.getStdin).getLine
  if line.isEmpty then return
  let line := line.trimAscii.toString
  let some answer ← LayerCase.answer ((line.splitOn " ").filter (· ≠ ""))
    | throw <| IO.userError s!"no case reads {line}"
  IO.println answer
  main
