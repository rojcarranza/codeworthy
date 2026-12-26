import Rules.Judge

/-
R5: a change's finding counts as old only when it pairs one to one with a finding on main of the
same check, file and line text.
Covers `new_findings`, `lint_run`, `lint_status`, `secret_run` and `secret_status` in
`crates/core/src/lib.rs`. Two findings are equal exactly when those three are. Of each finding the
change holds n times and main m times, n - m are new, so each of main's makes one of the change's
old and no more. Lint lets a change through only when no finding, under its own settings or main's,
is there more often than on main, whichever language and tool the findings are of, and Secrets only
when that holds in every version of the files.
-/
open Judge

theorem R5 :
    (∀ (change main : List Finding) (finding : Finding),
      (newFindings change main).count finding = change.count finding - main.count finding) ∧
    (∀ (language : Language) (tracked : List File) (pin : Pin)
        (own mains main : Option (List Finding)),
      lintStatus language tracked pin own mains main = Status.pass →
        ∃ own' mains' main', own = some own' ∧ mains = some mains' ∧ main = some main' ∧
          ∀ finding : Finding, own'.count finding ≤ main'.count finding ∧
            mains'.count finding ≤ main'.count finding) ∧
    (∀ (pin : Pin) (own mains : Option (List Version)),
      secretStatus pin own mains = Status.pass →
        ∃ own' mains', own = some own' ∧ mains = some mains' ∧
          ∀ version ∈ own' ++ mains', ∀ finding : Finding,
            version.found.count finding ≤ version.main.count finding) := by
  have counted : ∀ (change main : List Finding) (finding : Finding),
      (newFindings change main).count finding = change.count finding - main.count finding := by
    intro change
    induction change with
    | nil => intro main finding; simp [newFindings]
    | cons head rest ih =>
      intro main finding
      unfold newFindings
      split
      · rename_i member
        rw [ih, List.count_erase, List.count_cons]
        by_cases same : head = finding
        · subst same
          have some := List.count_pos_iff.mpr member
          simp
          omega
        · simp [same]
      · rename_i absent
        rw [List.count_cons, List.count_cons, ih]
        by_cases same : head = finding
        · subst same
          simp [List.count_eq_zero.mpr absent]
        · simp [same]
  have clean : ∀ change main : Option (List Finding), lintRun change main = some ToolRun.clean →
      ∃ change' main', change = some change' ∧ main = some main' ∧
        ∀ finding : Finding, change'.count finding ≤ main'.count finding := by
    intro change main ran
    rcases change with _ | change <;> rcases main with _ | main <;> simp only [lintRun] at ran <;>
      try contradiction
    split at ran
    · rename_i none
      refine ⟨change, main, rfl, rfl, fun finding => ?_⟩
      have zero := counted change main finding
      rw [List.isEmpty_iff.mp none] at zero
      simp at zero
      omega
    · contradiction
  have pair : ∀ own mains : Option ToolRun, stricter own mains = some ToolRun.clean →
      own = some ToolRun.clean ∧ mains = some ToolRun.clean := by
    intro own mains ran
    rcases own with _ | own <;> rcases mains with _ | mains <;>
      (try cases own) <;> (try cases mains) <;> simp_all [stricter]
  have ran_clean : ∀ (pin : Pin) (run : Option ToolRun), ranStatus pin run = Status.pass →
      run = some ToolRun.clean := by
    intro pin run passed
    unfold ranStatus at passed
    split at passed
    · split at passed <;> first | rfl | contradiction
    · contradiction
  have old : ∀ versions : Option (List Version), secretRun versions = some ToolRun.clean →
      ∃ known, versions = some known ∧ ∀ version ∈ known, ∀ finding : Finding,
        version.found.count finding ≤ version.main.count finding := by
    intro versions ran
    rcases versions with _ | known
    · simp [secretRun] at ran
    · refine ⟨known, rfl, fun version member finding => ?_⟩
      simp only [secretRun, Option.map_some, Option.some.injEq] at ran
      split at ran
      · rename_i all
        have none := List.isEmpty_iff.mp (List.all_eq_true.mp all version member)
        have zero := counted version.found version.main finding
        rw [none] at zero
        simp at zero
        omega
      · contradiction
  refine ⟨counted, ?_, fun pin own mains passed => ?_⟩
  rotate_left
  · obtain ⟨ownRan, mainsRan⟩ := pair _ _ (ran_clean pin _ passed)
    obtain ⟨own', ownIs, ownOld⟩ := old _ ownRan
    obtain ⟨mains', mainsIs, mainsOld⟩ := old _ mainsRan
    refine ⟨own', mains', ownIs, mainsIs, fun version member => ?_⟩
    rcases List.mem_append.mp member with mine | theirs
    · exact ownOld version mine
    · exact mainsOld version theirs
  intro language tracked pin own mains main passed
  have ran : stricter (lintRun own main) (lintRun mains main) = some ToolRun.clean := by
    unfold lintStatus toolStatus ranStatus at passed
    split at passed
    · exact ran_clean pin _ passed
    · contradiction
  obtain ⟨ownRan, mainsRan⟩ := pair _ _ ran
  obtain ⟨own', main', ownIs, mainIs, ownLe⟩ := clean _ _ ownRan
  obtain ⟨mains', main'', mainsIs, mainIs', mainsLe⟩ := clean _ _ mainsRan
  rw [mainIs] at mainIs'
  cases mainIs'
  exact ⟨own', mains', main', ownIs, mainsIs, mainIs, fun finding => ⟨ownLe finding, mainsLe finding⟩⟩
