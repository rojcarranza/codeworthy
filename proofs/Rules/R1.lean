import Rules.Judge

/-
R1: the gate never passes while one of its checks failed or did not run.
Covers `exit_code`, `format_status` and `pin_state` in `crates/core/src/lib.rs`: exit code 0
means that no result failed or did not run, the format check reads as pass only after a clean run
of a tool that matches its pins, and a tool matches only when there is a pin file and every one
allows the version found.
-/
open Judge

theorem R1 :
    (∀ results : List Status, exitCode results = 0 →
      ∀ status ∈ results, status ≠ Status.fail ∧ status ≠ Status.notRun) ∧
    (∀ (tracked : List String) (pin : Pin) (run : Option ToolRun),
      formatStatus tracked pin run = Status.pass →
        pin = Pin.matches ∧ run = some ToolRun.clean) ∧
    (∀ (sources : List (List String)) (found : Option String),
      pinState sources found = Pin.matches →
        sources ≠ [] ∧
          ∀ source ∈ sources, ∃ version, found = some version ∧ version ∈ source) := by
  refine ⟨?_, ?_, ?_⟩
  · intro results zero status member
    unfold exitCode done at zero
    split at zero
    · rename_i all
      have ok := List.all_eq_true.mp all status member
      cases status <;> simp_all [passing]
    · contradiction
  · intro tracked pin run passed
    unfold formatStatus at passed
    split at passed
    · split at passed
      · rename_i pinned
        split at passed <;> first | exact ⟨pinned, rfl⟩ | contradiction
      · contradiction
    · contradiction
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
