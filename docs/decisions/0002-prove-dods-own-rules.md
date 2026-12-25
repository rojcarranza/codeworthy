# 0002 dod's own core rules are proved

Status: accepted
Date: 2026-12-25

## Context

The product requirements, section 13, left proofs of dod's own code unpicked.
Since then the owner asked that no state machine, core logic, invariant or business rule read as done without a proof, TLA+ for state machines and Lean 4 for the rest.
dod is planned with that rule, so it applies to dod.
This changes what was approved, so the requirements change with it, and the owner decides by merging.

## Options considered

| Option | Gets | Gives up |
|---|---|---|
| Prove the 15 rules of section 10.1 of the design | A verdict's logic holds for every input of the proved functions | Lean and TLA+ work in each piece that touches a rule, and a piece waits while a proof does not close |
| Keep tests, properties and samples alone | A first version sooner | A wrong pass in an input no test tries stays possible |

## Decision

Prove them. TST-7 in the requirements holds it.
The rule binds dod's own repository only. It adds no rule to the standard that a project answers to.

## Consequences

Lean proves its own copy of each function. The same cases run through both, which cannot show that they agree on every input.

## How we will check that it holds

`scripts/proofs.sh` on every pull request refuses a finished piece whose rule has no passing proof.
