import Rules.Judge

/-
R6: the report says done exactly when every rule that applies was met by a check that ran, and
never by a stated line alone.
Covers `done`, `score`, `rule_status` and `tool_status` in `crates/core/src/lib.rs`: the verdict is
done exactly when every result is a pass or a rule set aside, so never with a stated one; the score
is full exactly then; where several checks judge a rule, the verdict is done exactly when every
rule has a check and each is a pass or set aside; and a tool's check reads as pass only after a
clean run.
-/
open Judge

theorem R6 :
    (∀ results : List Status,
      done results = true ↔ ∀ status ∈ results, status = Status.pass ∨ status = Status.doesNotApply) ∧
    (∀ results : List Status, done results = true → Status.stated ∉ results) ∧
    (∀ results : List Status, done results = true ↔ (score results).1 = (score results).2) ∧
    (∀ rules : List (List Status), done (rules.map ruleStatus) = true ↔
      ∀ checks ∈ rules, checks ≠ [] ∧
        ∀ status ∈ checks, status = Status.pass ∨ status = Status.doesNotApply) ∧
    (∀ (language : Language) (tracked : List File) (pin : Pin) (run : Option ToolRun),
      toolStatus language tracked pin run = Status.pass → run = some ToolRun.clean) := by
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
  have one : ∀ checks : List Status,
      (ruleStatus checks = Status.pass ∨ ruleStatus checks = Status.doesNotApply) ↔
        checks ≠ [] ∧ ∀ status ∈ checks, status = Status.pass ∨ status = Status.doesNotApply := by
    intro checks
    constructor
    · intro met
      unfold ruleStatus at met
      refine ⟨fun none => by simp [none] at met, fun status held => ?_⟩
      cases status <;> first | simp | skip
      · simp [held] at met
      · by_cases failed : Status.fail ∈ checks <;> simp [held, failed] at met
      · by_cases failed : Status.fail ∈ checks <;> by_cases missed : Status.notRun ∈ checks <;>
          simp [held, failed, missed] at met
    · intro ⟨filled, all⟩
      have failed : Status.fail ∉ checks := fun held => by simpa using all _ held
      have missed : Status.notRun ∉ checks := fun held => by simpa using all _ held
      have stated : Status.stated ∉ checks := fun held => by simpa using all _ held
      obtain ⟨status, held⟩ := List.exists_mem_of_ne_nil checks filled
      by_cases passed : Status.pass ∈ checks
      · simp [ruleStatus, failed, missed, stated, passed]
      · rcases all status held with is | is <;> subst is
        · contradiction
        · simp [ruleStatus, failed, missed, stated, passed, held]
  refine ⟨exact, ?_, full, ?_, ?_⟩
  · intro results finished member
    have met := (exact results).mp finished _ member
    simp at met
  · intro rules
    simp only [exact, List.mem_map, forall_exists_index, and_imp, forall_apply_eq_imp_iff₂, one]
  · intro language tracked pin run passed
    unfold toolStatus at passed
    split at passed
    · split at passed
      · split at passed <;> first | rfl | contradiction
      · contradiction
    · contradiction
