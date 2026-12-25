import Rules.Judge

/-
R1: the gate never passes while one of its checks failed or did not run.
Covers `exit_code` and `format_status` in `crates/core/src/lib.rs`: exit code 0 means that no
result failed or did not run, and the format check reads as pass only after a clean run.
-/
open Judge

theorem R1 :
    (∀ results : List Status, exitCode results = 0 →
      ∀ status ∈ results, status ≠ Status.fail ∧ status ≠ Status.notRun) ∧
    (∀ (tracked : List String) (run : Option ToolRun),
      formatStatus tracked run = Status.pass → run = some ToolRun.clean) := by
  constructor
  · intro results zero status member
    unfold exitCode at zero
    split at zero
    · rename_i all
      have ok := List.all_eq_true.mp all status member
      cases status <;> simp_all [passing]
    · contradiction
  · intro tracked run passed
    unfold formatStatus at passed
    split at passed
    · split at passed <;> first | rfl | contradiction
    · contradiction
