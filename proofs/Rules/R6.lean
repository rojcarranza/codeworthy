import Rules.Judge

/-
R6: the report says done exactly when every rule that applies was met by a check that ran, and
never by a stated line alone.
Covers `done`, `score` and `format_status` in `crates/core/src/lib.rs`: the verdict is done exactly
when every result is a pass or a rule set aside, so never with a stated one; the score is full
exactly then; and the format check reads as pass only after a clean run.
-/
open Judge

theorem R6 :
    (∀ results : List Status,
      done results = true ↔ ∀ status ∈ results, status = Status.pass ∨ status = Status.doesNotApply) ∧
    (∀ results : List Status, done results = true → Status.stated ∉ results) ∧
    (∀ results : List Status, done results = true ↔ (score results).1 = (score results).2) ∧
    (∀ (tracked : List String) (pin : Pin) (run : Option ToolRun),
      formatStatus tracked pin run = Status.pass → run = some ToolRun.clean) := by
  have exact : ∀ results : List Status,
      done results = true ↔ ∀ status ∈ results, status = Status.pass ∨ status = Status.doesNotApply := by
    intro results
    unfold done
    rw [List.all_eq_true]
    constructor
    · intro all status member
      have ok := all status member
      cases status <;> simp_all [passing]
    · intro all status member
      cases all status member <;> simp [*, passing]
  have le : ∀ results : List Status, (score results).1 ≤ (score results).2 := by
    intro results
    induction results with
    | nil => simp [score]
    | cons head tail ih =>
      simp only [score, List.countP_cons] at ih ⊢
      cases head <;> simp <;> omega
  have full : ∀ results : List Status, done results = true ↔ (score results).1 = (score results).2 := by
    intro results
    induction results with
    | nil => simp [done, score]
    | cons head tail ih =>
      have bound := le tail
      unfold done at ih ⊢
      simp only [score, List.countP_cons, List.all_cons] at ih bound ⊢
      cases head <;> simp [passing, ih] <;> omega
  refine ⟨exact, ?_, full, ?_⟩
  · intro results finished member
    have met := (exact results).mp finished _ member
    simp at met
  · intro tracked pin run passed
    unfold formatStatus at passed
    split at passed
    · split at passed
      · split at passed <;> first | rfl | contradiction
      · contradiction
    · contradiction
