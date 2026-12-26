import Rules.R1

/-
R2: a change is never judged more loosely than main's settings or its own would judge it.
Covers `stricter`, `lint_run`, `lint_status`, `tool_status`, `left_out` and `layer_status` in
`crates/core/src/lib.rs`. For each language, each check of Format and Lint runs under the change's
settings and under main's, and the gate lets the pair through exactly when it would let each through
alone. A test layer reads as pass only when it would with main's command left out of account, and
when each test that main's command finds on the change is one the change's commands run, a property
test in the property layer. The proof takes the runs and the tests found as given: that dod runs the
tool under main's settings, and asks for the tests of main's command, is shown by the samples in
`crates/dod/tests/e2e_lint.rs` for Rust, `e2e_shell.rs` for Shell and `e2e_layers.rs` for the layers.
-/
open Judge

theorem R2 :
    (∀ (language : Language) (tracked : List File) (pin : Pin) (own mains : Option ToolRun),
      done [toolStatus language tracked pin (stricter own mains)] = true ↔
        done [toolStatus language tracked pin own] = true ∧ done [toolStatus language tracked pin mains] = true) ∧
    (∀ (language : Language) (tracked : List File) (pin : Pin)
        (own mains main : Option (List Finding)),
      done [lintStatus language tracked pin own mains main] = true ↔
        done [lintStatus language tracked pin own own main] = true ∧
          done [lintStatus language tracked pin mains mains main] = true) ∧
    (∀ (code : List Bool) (facts : LayerFacts), layerStatus code facts = Status.pass →
      layerStatus code { facts with mains := some [] } = Status.pass ∧
        ∃ mains, facts.mains = some mains ∧ ∀ test ∈ mains, ∃ entry ∈ facts.change,
          entry.2 = test ∧ (facts.layer = Layer.property → entry.1 = Layer.property)) := by
  have both : ∀ (language : Language) (tracked : List File) (pin : Pin) (own mains : Option ToolRun),
      done [toolStatus language tracked pin (stricter own mains)] = true ↔
        done [toolStatus language tracked pin own] = true ∧ done [toolStatus language tracked pin mains] = true := by
    intro language tracked pin own mains
    unfold toolStatus ranStatus
    split
    · cases pin <;> rcases own with _ | own <;> rcases mains with _ | mains <;>
        (try cases own) <;> (try cases mains) <;> decide
    · simp [done, passing]
  have same : ∀ run : Option ToolRun, stricter run run = run := by
    intro run
    rcases run with _ | run <;> (try cases run) <;> rfl
  refine ⟨both, fun language tracked pin own mains main => ?_, ?_⟩
  · unfold lintStatus
    rw [same, same]
    exact both language tracked pin (lintRun own main) (lintRun mains main)
  · intro code facts passed
    obtain ⟨named, pinned, own, mains⟩ := layer_clean code facts passed
    constructor
    · unfold layerStatus at passed ⊢
      split at passed
      · rename_i applies
        rw [ite_eq_left applies]
        have some_named : (runner facts.layer facts.command).isNone = false := by
          cases has : runner facts.layer facts.command
          · rw [has] at named; contradiction
          · rfl
        simp [some_named, own, pinned, keptRun, leftOut, stricter, ranStatus]
      · contradiction
    · rcases known : facts.mains with _ | found
      · simp [keptRun, known] at mains
      · refine ⟨found, rfl, fun test member => ?_⟩
        simp only [keptRun, known, Option.map_some, Option.some.injEq] at mains
        split at mains
        · rename_i none_left
          have kept : runs facts.layer facts.change test = true := by
            cases has : runs facts.layer facts.change test
            · have left : test ∈ leftOut facts.layer found facts.change :=
                List.mem_filter.mpr ⟨member, by simp [has]⟩
              rw [List.isEmpty_iff.mp none_left] at left
              contradiction
            · rfl
          obtain ⟨entry, inside, same⟩ := List.any_eq_true.mp kept
          simp only [Bool.and_eq_true, Bool.or_eq_true, decide_eq_true_eq] at same
          exact ⟨entry, inside, same.1, fun is => same.2.resolve_left (fun other => other is)⟩
        · contradiction
