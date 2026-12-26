import Rules.Judge

/-
R1: the gate never passes while one of its checks failed or did not run.
Covers `exit_code`, `tool_status`, `lint_status` and `pin_state` in `crates/core/src/lib.rs`: exit
code 0 means that no result failed or did not run, Format and Types read as pass only after a clean
run of a tool that matches its pins, Lint only after a clean run under each side's settings, and a
tool matches only when there is a pin file and every one allows the version found.
-/
open Judge

theorem R1 :
    (∀ results : List Status, exitCode results = 0 →
      ∀ status ∈ results, status ≠ Status.fail ∧ status ≠ Status.notRun) ∧
    (∀ (tracked : List String) (pin : Pin) (run : Option ToolRun),
      toolStatus tracked pin run = Status.pass →
        pin = Pin.matches ∧ run = some ToolRun.clean) ∧
    (∀ (tracked : List String) (pin : Pin) (own mains main : Option (List Finding)),
      lintStatus tracked pin own mains main = Status.pass →
        pin = Pin.matches ∧ lintRun own main = some ToolRun.clean ∧
          lintRun mains main = some ToolRun.clean) ∧
    (∀ (sources : List (List String)) (found : Option String),
      pinState sources found = Pin.matches →
        sources ≠ [] ∧
          ∀ source ∈ sources, ∃ version, found = some version ∧ version ∈ source) := by
  have tool : ∀ (tracked : List String) (pin : Pin) (run : Option ToolRun),
      toolStatus tracked pin run = Status.pass →
        pin = Pin.matches ∧ run = some ToolRun.clean := by
    intro tracked pin run passed
    unfold toolStatus at passed
    split at passed
    · split at passed
      · rename_i pinned
        split at passed <;> first | exact ⟨pinned, rfl⟩ | contradiction
      · contradiction
    · contradiction
  have pair : ∀ own mains : Option ToolRun, stricter own mains = some ToolRun.clean →
      own = some ToolRun.clean ∧ mains = some ToolRun.clean := by
    intro own mains ran
    rcases own with _ | own <;> rcases mains with _ | mains <;>
      (try cases own) <;> (try cases mains) <;> simp_all [stricter]
  refine ⟨?_, tool, fun tracked pin own mains main passed => ?_, ?_⟩
  · intro results zero status member
    unfold exitCode done at zero
    split at zero
    · rename_i all
      have ok := List.all_eq_true.mp all status member
      cases status <;> simp_all [passing]
    · contradiction
  · obtain ⟨pinned, ran⟩ := tool tracked pin _ passed
    exact ⟨pinned, pair _ _ ran⟩
  · intro sources found matched
    unfold pinState at matched
    split at matched
    · contradiction
    · rename_i filled
      split at matched
      · rename_i all
        refine ⟨by simpa using filled, fun source member => ?_⟩
        have ok := List.all_eq_true.mp all source member
        cases found <;> simp_all
      · contradiction
