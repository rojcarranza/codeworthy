import Rules.Judge

/-
R9: a rule is set aside only when the condition it names holds on the tracked files or on the
change. The rules built so far are Format, Types and Lint, whose condition is that no Rust file is
tracked.
Covers `tool_status`, which judges Format and Types, and `lint_status` in
`crates/core/src/lib.rs`.
-/
open Judge

theorem R9 :
    (∀ (tracked : List String) (pin : Pin) (run : Option ToolRun),
      toolStatus tracked pin run = Status.doesNotApply →
        ∀ path ∈ tracked, isRust path = false) ∧
    (∀ (tracked : List String) (pin : Pin) (own mains main : Option (List Finding)),
      lintStatus tracked pin own mains main = Status.doesNotApply →
        ∀ path ∈ tracked, isRust path = false) := by
  have tool : ∀ (tracked : List String) (pin : Pin) (run : Option ToolRun),
      toolStatus tracked pin run = Status.doesNotApply →
        ∀ path ∈ tracked, isRust path = false := by
    intro tracked pin run aside path member
    unfold toolStatus at aside
    split at aside
    · split at aside
      · split at aside <;> contradiction
      · contradiction
    · rename_i none
      cases rust : isRust path
      · rfl
      · exact absurd (List.any_eq_true.mpr ⟨path, member, rust⟩) none
  exact ⟨tool, fun tracked pin own mains main => tool tracked pin _⟩
