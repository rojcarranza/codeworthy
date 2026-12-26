import Rules.Judge

/-
R8: a broken marker around the standard's block never lets the gate pass.
Covers `mark`, `block_state`, `rule_file_status` and `exit_code` in `crates/core/src/lib.rs`: when
the rule file's result is among the results, exit code 0 means that the rule file was read, and
that either no line of it names the markers, or one start marker stands before one end marker and
no other line names them. Such a file does pass, so the rule refuses nothing else.
-/
open Judge

/-- No line names the markers, or one start marker stands before one end marker alone. -/
def Sound (lines : List String) : Prop :=
  (∀ line ∈ lines, mark line = none) ∨
  ∃ before inside after,
    lines = before ++ blockStart :: (inside ++ blockEnd :: after) ∧
      ∀ line ∈ before ++ inside ++ after, mark line = none

theorem markStart (line : String) (h : mark line = some .start) : line = blockStart := by
  unfold mark at h
  split at h
  · assumption
  · split at h
    · simp at h
    · split at h <;> simp at h

theorem markStop (line : String) (h : mark line = some .stop) : line = blockEnd := by
  unfold mark at h
  split at h
  · simp at h
  · split at h
    · assumption
    · split at h <;> simp at h

theorem ofStart : mark blockStart = some .start := by simp [mark]

theorem ofEnd : mark blockEnd = some .stop := by
  have differ : blockEnd ≠ blockStart := by decide
  simp [mark, differ]

theorem sound (lines : List String) : blockState lines ≠ .broken ↔ Sound lines := by
  constructor
  · intro whole
    unfold blockState at whole
    split at whole
    · rename_i nothing
      exact Or.inl (List.filterMap_eq_nil_iff.mp nothing)
    · rename_i both
      right
      obtain ⟨before, first, rest, split, clear, isStart, later⟩ := List.filterMap_eq_cons_iff.mp both
      obtain ⟨inside, second, after, split', clear', isStop, last⟩ := List.filterMap_eq_cons_iff.mp later
      refine ⟨before, inside, after, ?_, ?_⟩
      · rw [split, split', markStart _ isStart, markStop _ isStop]
      · intro line member
        have none := List.filterMap_eq_nil_iff.mp last
        simp only [List.mem_append] at member
        rcases member with (h | h) | h
        · exact clear _ h
        · exact clear' _ h
        · exact none _ h
    · contradiction
  · rintro (nothing | ⟨before, inside, after, rfl, clear⟩)
    · simp [blockState, List.filterMap_eq_nil_iff.mpr nothing]
    · have quiet : ∀ part : List String, (∀ line ∈ part, line ∈ before ++ inside ++ after) →
          part.filterMap mark = [] := fun part within =>
        List.filterMap_eq_nil_iff.mpr fun line member => clear line (within line member)
      have b := quiet before (by simp_all)
      have i := quiet inside (by simp_all)
      have a := quiet after (by simp_all)
      simp [blockState, List.filterMap_append, ofStart, ofEnd, b, i, a]

theorem R8 :
    (∀ (read : Option (List String)) (results : List Status),
      ruleFileStatus (read.map blockState) ∈ results → exitCode results = 0 →
        ∃ lines, read = some lines ∧ Sound lines) ∧
    (∀ lines : List String, Sound lines → ruleFileStatus (some (blockState lines)) = Status.pass) := by
  constructor
  · intro read results member zero
    have finished : done results = true := by
      unfold exitCode at zero
      split at zero
      · assumption
      · contradiction
    have ok := List.all_eq_true.mp finished _ member
    cases read with
    | none => simp [ruleFileStatus, passing] at ok
    | some lines =>
      refine ⟨lines, rfl, (sound lines).mp fun broken => ?_⟩
      simp [broken, ruleFileStatus, passing] at ok
  · intro lines whole
    have kept := (sound lines).mpr whole
    cases state : blockState lines <;> simp_all [ruleFileStatus]
