import Rules.Judge
-- No proof uses it. The cases do, and `scripts/proofs.sh` builds only what a proof imports.
import Rules.LayerCase

/-
R1: the gate never passes while one of its checks failed or did not run.
Covers `exit_code`, `rule_status`, `tool_status`, `lint_status`, `layer_status`, `stage_tests`,
`pin_state`, `age` and `proven_merge_status` in `crates/core/src/lib.rs`: exit code 0 means that no
result failed or did not run, and that no check of any rule did, for a rule judged by several; a
check of Format or Types reads as pass only after a clean run of a tool that matches its pins, one
of Lint only when the findings on main and those of the change under each side's settings are known
and none is new; a test layer reads as pass only after a clean run of a pinned runner whose tests
are known, and what main's command finds too; the first stage gives the static layer its tests only
when each of its checks has a result, or one failed; and a tool matches only when there is a pin
file and every one allows the version found. With Proven merge among the checks, exit code 0 also
means that the branch holds main's newest commit on the host, that dod's releases were read, and
that each names a version no higher than the dod that ran.
-/
open Judge

/-- A tool reads as pass only when it matches its pins and ran clean. -/
theorem ran_clean (pin : Pin) (run : Option ToolRun) (passed : ranStatus pin run = Status.pass) :
    pin = Pin.matches ∧ run = some ToolRun.clean := by
  unfold ranStatus at passed
  split at passed
  · rename_i pinned
    split at passed <;> first | exact ⟨pinned, rfl⟩ | contradiction
  · contradiction

/-- The runs under both sides' settings are clean only when each one is. -/
theorem both_clean (own mains : Option ToolRun) (ran : stricter own mains = some ToolRun.clean) :
    own = some ToolRun.clean ∧ mains = some ToolRun.clean := by
  rcases own with _ | own <;> rcases mains with _ | mains <;>
    (try cases own) <;> (try cases mains) <;> simp_all [stricter]

/-- What a test layer has when it reads as pass. -/
theorem layer_clean (code : List Bool) (facts : LayerFacts)
    (passed : layerStatus code facts = Status.pass) :
    (runner facts.layer facts.command).isSome = true ∧ facts.pin = Pin.matches ∧
      testsRun facts.layer facts.tests = some ToolRun.clean ∧
      keptRun facts = some ToolRun.clean := by
  unfold layerStatus at passed
  split at passed
  · split at passed
    · contradiction
    · rename_i known
      obtain ⟨pinned, ran⟩ := ran_clean _ _ passed
      obtain ⟨own, mains⟩ := both_clean _ _ ran
      exact ⟨by simpa [Option.isSome_iff_ne_none] using known, pinned, own, mains⟩
  · contradiction

/-- The static layer has no failed test only when every check of the first stage was met. -/
theorem stage_clean (results : List Status) (tests : List Test)
    (known : stageTests results = some tests) (all : ∀ test ∈ tests, test.passed = true) :
    done results = true := by
  unfold stageTests at known
  split at known
  · rename_i judged
    rw [Bool.or_eq_true] at judged
    rcases judged with met | failed
    · exact met
    · cases known
      have test := all { passed := false, cases := 0 }
        (List.mem_filterMap.mpr ⟨Status.fail, by simpa using failed, rfl⟩)
      contradiction
  · contradiction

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
    (∀ (code : List Bool) (facts : LayerFacts), layerStatus code facts = Status.pass →
      facts.pin = Pin.matches ∧ testsRun facts.layer facts.tests = some ToolRun.clean ∧
        facts.mains.isSome = true) ∧
    (∀ (results : List Status) (tests : List Test), stageTests results = some tests →
      (∀ test ∈ tests, test.passed = true) →
        ∀ status ∈ results, status ≠ Status.fail ∧ status ≠ Status.notRun) ∧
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
    · exact ran_clean _ _ passed
    · contradiction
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
  refine ⟨gate, every, tool, fun language tracked pin own mains main passed => ?_,
    fun code facts passed => ?_, fun results tests known all =>
      gate results (by simp [exitCode, stage_clean _ _ known all]), ?_, ?_⟩
  · obtain ⟨pinned, ran⟩ := tool language tracked pin _ passed
    obtain ⟨own_clean, mains_clean⟩ := both_clean _ _ ran
    obtain ⟨found, old, own_known, main_known, own_none⟩ := clean _ _ own_clean
    obtain ⟨other, same, mains_known, main_same, mains_none⟩ := clean _ _ mains_clean
    cases main_known.symm.trans main_same
    exact ⟨pinned, old, main_known, ⟨found, own_known, own_none⟩, other, mains_known, mains_none⟩
  · obtain ⟨_, pinned, own, mains⟩ := layer_clean code facts passed
    refine ⟨pinned, own, ?_⟩
    rcases has : facts.mains with _ | mains
    · simp [keptRun, has] at mains
    · rfl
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
