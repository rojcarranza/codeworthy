import Rules.Judge

/-
R1: the gate never passes while one of its checks failed or did not run.
Covers `exit_code`, `rule_status`, `tool_status`, `lint_status`, `pin_state`, `age` and
`proven_merge_status` in `crates/core/src/lib.rs`: exit code 0 means that no result failed or did
not run, and that no check of any rule did, for a rule judged by several; a check of Format or Types
reads as pass only after a clean run of a tool that matches its pins, one of Lint only when the
findings on main and those of the change under each side's settings are known and none is new; and a
tool matches only when there is a pin file and every one allows the version found. With Proven merge
among the checks, exit code 0 also means that the branch holds main's newest commit on the host,
that dod's releases were read, and that each names a version no higher than the dod that ran.
-/
open Judge

theorem R1 :
    (∀ results : List Status, exitCode results = 0 →
      ∀ status ∈ results, status ≠ Status.fail ∧ status ≠ Status.notRun) ∧
    (∀ rules : List (List Status), exitCode (rules.map ruleStatus) = 0 →
      ∀ checks ∈ rules, checks ≠ [] ∧
        ∀ status ∈ checks, status ≠ Status.fail ∧ status ≠ Status.notRun) ∧
    (∀ (language : Language) (tracked : List File) (pin : Pin) (run : Option ToolRun),
      toolStatus language tracked pin run = Status.pass →
        pin = Pin.matches ∧ run = some ToolRun.clean) ∧
    (∀ (language : Language) (tracked : List File) (pin : Pin)
        (own mains main : Option (List Finding)),
      lintStatus language tracked pin own mains main = Status.pass →
        pin = Pin.matches ∧ ∃ old, main = some old ∧
          (∃ found, own = some found ∧ newFindings found old = []) ∧
            ∃ found, mains = some found ∧ newFindings found old = []) ∧
    (∀ (sources : List (List String)) (found : Option String),
      pinState sources found = Pin.matches →
        sources ≠ [] ∧
          ∀ source ∈ sources, ∃ version, found = some version ∧ version ∈ source) ∧
    (∀ (own : String) (released : Option (List String)) (holds : Option Bool)
        (rules : List (List Status)), exitCode (rules.map ruleStatus) = 0 →
      ∀ checks ∈ rules, provenMergeStatus (age own released) holds ∈ checks →
        holds = some true ∧ ∃ mine tags, tagVersion own = some mine ∧ released = some tags ∧
          ∀ tag ∈ tags, ∃ theirs, tagVersion tag = some theirs ∧ newer theirs mine = false) := by
  have gate : ∀ results : List Status, exitCode results = 0 →
      ∀ status ∈ results, status ≠ Status.fail ∧ status ≠ Status.notRun := by
    intro results zero status member
    unfold exitCode done at zero
    split at zero
    · rename_i all
      have ok := List.all_eq_true.mp all status member
      cases status <;> simp_all [passing]
    · contradiction
  have tool : ∀ (language : Language) (tracked : List File) (pin : Pin) (run : Option ToolRun),
      toolStatus language tracked pin run = Status.pass →
        pin = Pin.matches ∧ run = some ToolRun.clean := by
    intro language tracked pin run passed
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
  have clean : ∀ change main : Option (List Finding), lintRun change main = some ToolRun.clean →
      ∃ found old, change = some found ∧ main = some old ∧ newFindings found old = [] := by
    intro change main ran
    unfold lintRun at ran
    split at ran
    · split at ran
      · rename_i found old none_new
        exact ⟨found, old, rfl, rfl, List.isEmpty_iff.mp none_new⟩
      · contradiction
    · contradiction
  have every : ∀ rules : List (List Status), exitCode (rules.map ruleStatus) = 0 →
      ∀ checks ∈ rules, checks ≠ [] ∧
        ∀ status ∈ checks, status ≠ Status.fail ∧ status ≠ Status.notRun := by
    intro rules zero checks member
    have ok := gate _ zero _ (List.mem_map_of_mem member)
    unfold ruleStatus at ok
    refine ⟨fun none => ?_, fun status held => ⟨fun failed => ?_, fun missed => ?_⟩⟩
    · subst none
      simp at ok
    · subst failed
      simp [held] at ok
    · subst missed
      by_cases failed : Status.fail ∈ checks <;> simp [held, failed] at ok
  refine ⟨gate, every, tool, fun language tracked pin own mains main passed => ?_, ?_, ?_⟩
  · obtain ⟨pinned, ran⟩ := tool language tracked pin _ passed
    obtain ⟨own_clean, mains_clean⟩ := pair _ _ ran
    obtain ⟨found, old, own_known, main_known, own_none⟩ := clean _ _ own_clean
    obtain ⟨other, same, mains_known, main_same, mains_none⟩ := clean _ _ mains_clean
    cases main_known.symm.trans main_same
    exact ⟨pinned, old, main_known, ⟨found, own_known, own_none⟩, other, mains_known, mains_none⟩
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
  · intro own released holds rules zero checks held_by member
    obtain ⟨no_fail, no_gap⟩ := (every rules zero checks held_by).2 _ member
    have both : age own released = .newest ∧ holds = some true := by
      cases state : age own released <;> rcases holds with _ | _ | _ <;>
        simp_all [provenMergeStatus]
    obtain ⟨newest, held⟩ := both
    refine ⟨held, ?_⟩
    unfold age at newest
    split at newest
    · rename_i mine tags mine_read
      refine ⟨mine, tags, mine_read, rfl, fun tag tag_in => ?_⟩
      split at newest
      · contradiction
      · rename_i none_newer
        split at newest
        · contradiction
        · rename_i all_read
          cases theirs : tagVersion tag with
          | none => exact absurd (List.any_eq_true.mpr ⟨tag, tag_in, by simp [theirs]⟩) all_read
          | some theirs' =>
            refine ⟨theirs', rfl, ?_⟩
            cases higher : newer theirs' mine
            · rfl
            · exact absurd (List.any_eq_true.mpr
                ⟨theirs', List.mem_filterMap.mpr ⟨tag, tag_in, theirs⟩, higher⟩) none_newer
    · contradiction
