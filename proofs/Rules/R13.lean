import Rules.R1

/-
R13: a test layer with no command, or in which no test ran and passed, always fails.
Covers `runner`, `prop_test`, `tests_run`, `stage_tests` and `layer_status` in
`crates/core/src/lib.rs`, in a project with code. A layer whose command is missing, or starts a
program that reports no tests, reads as fail whatever else is known. So does one whose pinned runner
reports no test that passed, and a property layer with a test that tried no input. A test of
`dod prop` that ran on no input, or that failed on one, makes any layer fail. A layer whose runner
left no report reads as not run, and the gate refuses that too. The proof takes the runner's report
as given: that dod reads it rightly is shown by the samples in `crates/dod/tests/e2e_layers.rs` for
cargo-nextest, and in `e2e_shell_layers.rs` beside it for bats and `dod prop`.
-/
open Judge

/-- What a layer has when its tests count as clean. -/
theorem tests_clean (layer : Layer) (tests : Option (List Test))
    (ran : testsRun layer tests = some ToolRun.clean) :
    ∃ known, tests = some known ∧ known ≠ [] ∧
      ∀ test ∈ known, test.passed = true ∧ (layer = Layer.property → 0 < test.cases) := by
  rcases tests with _ | known
  · simp [testsRun] at ran
  · refine ⟨known, rfl, ?_⟩
    simp only [testsRun, Option.map_some, Option.some.injEq] at ran
    split at ran
    · rename_i sound
      simp only [Bool.and_eq_true, Bool.not_eq_true', List.isEmpty_eq_false_iff] at sound
      refine ⟨sound.1, fun test member => ?_⟩
      have ok := List.all_eq_true.mp sound.2 test member
      simp only [isSound, Bool.and_eq_true, Bool.or_eq_true, decide_eq_true_eq] at ok
      exact ⟨ok.1, fun is => ok.2.resolve_left (fun other => other is)⟩
    · contradiction

/-- Tests that count as findings make a layer fail, whatever main's command says. -/
theorem tests_fail (code : List Bool) (facts : LayerFacts) (applies : true ∈ code)
    (pinned : facts.pin = Pin.matches)
    (ran : testsRun facts.layer facts.tests = some ToolRun.findings) :
    layerStatus code facts = Status.fail := by
  unfold layerStatus
  rw [ite_eq_left (by simpa using applies)]
  split
  · rfl
  · simp [ranStatus, pinned, ran, stricter]

/-- A test of `dod prop` passed only when it ran, and held for every input that it ran on. -/
theorem prop_held (held : List Bool) (passed : (propTest held).passed = true) :
    held ≠ [] ∧ ∀ input ∈ held, input = true := by
  simp only [propTest, Bool.and_eq_true, Bool.not_eq_true', List.isEmpty_eq_false_iff] at passed
  exact ⟨passed.1, fun input member => List.all_eq_true.mp passed.2 input member⟩

theorem R13 :
    (∀ (code : List Bool) (facts : LayerFacts), true ∈ code → facts.command = [] →
      layerStatus code facts = Status.fail) ∧
    (∀ (code : List Bool) (facts : LayerFacts), true ∈ code →
      runner facts.layer facts.command = none → layerStatus code facts = Status.fail) ∧
    (∀ (code : List Bool) (facts : LayerFacts) (tests : List Test), true ∈ code →
      facts.pin = Pin.matches → facts.tests = some tests → (∀ test ∈ tests, test.passed = false) →
        layerStatus code facts = Status.fail) ∧
    (∀ (code : List Bool) (facts : LayerFacts) (tests : List Test), true ∈ code →
      facts.pin = Pin.matches → facts.layer = Layer.property → facts.tests = some tests →
        (∃ test ∈ tests, test.cases = 0) → layerStatus code facts = Status.fail) ∧
    (∀ (code : List Bool) (facts : LayerFacts) (runs : List (List Bool)), true ∈ code →
      facts.pin = Pin.matches → facts.tests = some (runs.map propTest) →
        (∃ held ∈ runs, held = [] ∨ false ∈ held) → layerStatus code facts = Status.fail) ∧
    (∀ held : List Bool, (propTest held).passed = true → (propTest held).cases = held.length) ∧
    (∀ (code : List Bool) (facts : LayerFacts), layerStatus code facts = Status.pass →
      facts.command ≠ [] ∧ ∃ tests, facts.tests = some tests ∧ (∃ test ∈ tests, test.passed = true) ∧
        ∀ test ∈ tests, test.passed = true ∧ (facts.layer = Layer.property → 0 < test.cases)) ∧
    (∀ (code : List Bool) (facts : LayerFacts) (others : List Status), true ∈ code →
      (facts.command = [] ∨
        ∀ tests, facts.tests = some tests → ∀ test ∈ tests, test.passed = false) →
          exitCode (layerStatus code facts :: others) = 1) := by
  have none_named : ∀ facts : LayerFacts, facts.command = [] →
      runner facts.layer facts.command = none := by
    intro facts empty
    rw [empty]
    unfold runner
    split <;> simp
  have unknown : ∀ (code : List Bool) (facts : LayerFacts), true ∈ code →
      runner facts.layer facts.command = none → layerStatus code facts = Status.fail := by
    intro code facts applies none
    unfold layerStatus
    rw [ite_eq_left (by simpa using applies), ite_eq_left (by simp [none])]
  have some_passed : ∀ (code : List Bool) (facts : LayerFacts),
      layerStatus code facts = Status.pass →
        facts.command ≠ [] ∧ ∃ tests, facts.tests = some tests ∧
          (∃ test ∈ tests, test.passed = true) ∧ ∀ test ∈ tests, test.passed = true ∧
            (facts.layer = Layer.property → 0 < test.cases) := by
    intro code facts passed
    obtain ⟨named, _, own, _⟩ := layer_clean code facts passed
    obtain ⟨tests, known, filled, all⟩ := tests_clean _ _ own
    refine ⟨fun empty => ?_, tests, known, ?_, all⟩
    · rw [none_named facts empty] at named
      contradiction
    · obtain ⟨test, member⟩ := List.exists_mem_of_ne_nil tests filled
      exact ⟨test, member, (all test member).1⟩
  refine ⟨fun code facts applies empty => unknown code facts applies (none_named facts empty),
    unknown, ?_, ?_, ?_, ?_, some_passed, ?_⟩
  · intro code facts tests applies pinned known none_passed
    refine tests_fail code facts applies pinned ?_
    rw [known]
    rcases tests with _ | ⟨test, rest⟩
    · simp [testsRun]
    · simp [testsRun, isSound, none_passed test (by simp)]
  · intro code facts tests applies pinned property known none_tried
    refine tests_fail code facts applies pinned ?_
    obtain ⟨test, member, zero⟩ := none_tried
    have unsound : isSound facts.layer test = false := by simp [isSound, property, zero]
    simp only [known, testsRun, Option.map_some]
    rw [ite_eq_right]
    intro sound
    simp only [Bool.and_eq_true] at sound
    rw [List.all_eq_true.mp sound.2 test member] at unsound
    contradiction
  · intro code facts runs applies pinned known broken
    refine tests_fail code facts applies pinned ?_
    obtain ⟨held, member, why⟩ := broken
    have refused : (propTest held).passed = false := by
      cases passed : (propTest held).passed
      · rfl
      · obtain ⟨some_input, all⟩ := prop_held held passed
        rcases why with none | failed
        · exact absurd none some_input
        · exact absurd (all false failed) (by decide)
    simp only [known, testsRun, Option.map_some]
    rw [ite_eq_right]
    intro sound
    simp only [Bool.and_eq_true] at sound
    have ok := List.all_eq_true.mp sound.2 _ (List.mem_map_of_mem member)
    simp [isSound, refused] at ok
  · intro held passed
    simp only [propTest]
    exact List.countP_eq_length.mpr (prop_held held passed).2
  · intro code facts others applies none_passed
    have refused : layerStatus code facts ≠ Status.pass := by
      intro passed
      obtain ⟨named, tests, known, ⟨test, member, ok⟩, _⟩ := some_passed code facts passed
      rcases none_passed with empty | none_passed
      · exact named empty
      · rw [none_passed tests known test member] at ok
        contradiction
    have applying : layerStatus code facts ≠ Status.doesNotApply := by
      unfold layerStatus
      rw [ite_eq_left (by simpa using applies)]
      split
      · decide
      · unfold ranStatus
        split
        · split <;> decide
        · decide
    unfold exitCode done
    cases status : layerStatus code facts <;> simp_all [passing]
