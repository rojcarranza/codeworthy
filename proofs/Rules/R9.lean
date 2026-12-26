import Rules.Judge

/-
R9: a rule is set aside only when the condition it names holds on the tracked files or on the
change. The rules built so far are Types, whose condition is that no Rust file is tracked, and
Format and Lint, whose condition is that no file in Rust or Shell is.
Covers `tool_status`, `lint_status` and `rule_status` in `crates/core/src/lib.rs`: a check is set
aside only when no tracked file is in its language, a rule only when it has checks and each of them
is, and so Format, with a check for each language, and Lint, with one for Rust and two for Shell,
only when every tracked file is in neither.
-/
open Judge

theorem R9 :
    (∀ (language : Language) (tracked : List File) (pin : Pin) (run : Option ToolRun),
      toolStatus language tracked pin run = Status.doesNotApply →
        ∀ file ∈ tracked, language.holds file = false) ∧
    (∀ (language : Language) (tracked : List File) (pin : Pin)
        (own mains main : Option (List Finding)),
      lintStatus language tracked pin own mains main = Status.doesNotApply →
        ∀ file ∈ tracked, language.holds file = false) ∧
    (∀ checks : List Status, ruleStatus checks = Status.doesNotApply →
      checks ≠ [] ∧ ∀ status ∈ checks, status = Status.doesNotApply) ∧
    (∀ (tracked : List File) (rustPin shellPin : Pin) (rustRun shellRun : Option ToolRun),
      ruleStatus [toolStatus .rust tracked rustPin rustRun,
        toolStatus .shell tracked shellPin shellRun] = Status.doesNotApply →
          ∀ file ∈ tracked, ∀ language : Language, language.holds file = false) ∧
    (∀ (tracked : List File) (clippy shellcheck shfmt : Pin)
        (a b c d e f g h i : Option (List Finding)),
      ruleStatus [lintStatus .rust tracked clippy a b c, lintStatus .shell tracked shellcheck d e f,
        lintStatus .shell tracked shfmt g h i] = Status.doesNotApply →
          ∀ file ∈ tracked, ∀ language : Language, language.holds file = false) := by
  have tool : ∀ (language : Language) (tracked : List File) (pin : Pin) (run : Option ToolRun),
      toolStatus language tracked pin run = Status.doesNotApply →
        ∀ file ∈ tracked, language.holds file = false := by
    intro language tracked pin run aside file member
    unfold toolStatus at aside
    split at aside
    · split at aside
      · split at aside <;> contradiction
      · contradiction
    · rename_i none
      cases held : language.holds file
      · rfl
      · exact absurd (List.any_eq_true.mpr ⟨file, member, held⟩) none
  have rule : ∀ checks : List Status, ruleStatus checks = Status.doesNotApply →
      checks ≠ [] ∧ ∀ status ∈ checks, status = Status.doesNotApply := by
    intro checks aside
    unfold ruleStatus at aside
    refine ⟨fun none => by simp [none] at aside, fun status held => ?_⟩
    by_cases failed : Status.fail ∈ checks <;> by_cases missed : Status.notRun ∈ checks <;>
      by_cases stated : Status.stated ∈ checks <;> by_cases passed : Status.pass ∈ checks <;>
        simp [failed, missed, stated, passed] at aside
    cases status <;> first | rfl | contradiction
  refine ⟨tool, fun language tracked pin own mains main => tool language tracked pin _, rule, ?_, ?_⟩
  · intro tracked rustPin shellPin rustRun shellRun aside file member language
    have all := (rule _ aside).2
    cases language
    · exact tool _ _ rustPin rustRun (all _ (by simp)) file member
    · exact tool _ _ shellPin shellRun (all _ (by simp)) file member
  · intro tracked clippy shellcheck shfmt a b c d e f g h i aside file member language
    have all := (rule _ aside).2
    cases language
    · exact tool _ _ _ _ (all (lintStatus .rust tracked clippy a b c) (by simp)) file member
    · exact tool _ _ _ _ (all (lintStatus .shell tracked shellcheck d e f) (by simp)) file member
