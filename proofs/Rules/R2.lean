import Rules.Judge

/-
R2: a change is never judged more loosely than main's settings or its own would judge it.
Covers `stricter`, `lint_run`, `lint_status` and `tool_status` in `crates/core/src/lib.rs`. For
each language, each check of Format and Lint runs under the change's settings and under main's, and
the gate lets the pair through exactly when it would let each through alone. The proof takes both
runs as given: that dod runs the tool under main's settings is shown by the samples in
`crates/dod/tests/e2e_lint.rs` for Rust and `crates/dod/tests/e2e_shell.rs` for Shell.
-/
open Judge

theorem R2 :
    (∀ (language : Language) (tracked : List File) (pin : Pin) (own mains : Option ToolRun),
      done [toolStatus language tracked pin (stricter own mains)] = true ↔
        done [toolStatus language tracked pin own] = true ∧ done [toolStatus language tracked pin mains] = true) ∧
    (∀ (language : Language) (tracked : List File) (pin : Pin)
        (own mains main : Option (List Finding)),
      done [lintStatus language tracked pin own mains main] = true ↔
        done [lintStatus language tracked pin own own main] = true ∧
          done [lintStatus language tracked pin mains mains main] = true) := by
  have both : ∀ (language : Language) (tracked : List File) (pin : Pin) (own mains : Option ToolRun),
      done [toolStatus language tracked pin (stricter own mains)] = true ↔
        done [toolStatus language tracked pin own] = true ∧ done [toolStatus language tracked pin mains] = true := by
    intro language tracked pin own mains
    unfold toolStatus
    split
    · cases pin <;> rcases own with _ | own <;> rcases mains with _ | mains <;>
        (try cases own) <;> (try cases mains) <;> decide
    · simp [done, passing]
  have same : ∀ run : Option ToolRun, stricter run run = run := by
    intro run
    rcases run with _ | run <;> (try cases run) <;> rfl
  refine ⟨both, ?_⟩
  intro language tracked pin own mains main
  unfold lintStatus
  rw [same, same]
  exact both language tracked pin (lintRun own main) (lintRun mains main)
