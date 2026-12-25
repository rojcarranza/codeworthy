import Rules.Judge

/-
R9: a rule is set aside only when the condition it names holds on the tracked files or on the
change. The one rule built so far is Format, whose condition is that no Rust file is tracked.
Covers `format_status` in `crates/core/src/lib.rs`.
-/
open Judge

theorem R9 :
    ∀ (tracked : List String) (pin : Pin) (run : Option ToolRun),
      formatStatus tracked pin run = Status.doesNotApply →
        ∀ path ∈ tracked, isRust path = false := by
  intro tracked pin run aside path member
  unfold formatStatus at aside
  split at aside
  · split at aside
    · split at aside <;> contradiction
    · contradiction
  · rename_i none
    cases rust : isRust path
    · rfl
    · exact absurd (List.any_eq_true.mpr ⟨path, member, rust⟩) none
