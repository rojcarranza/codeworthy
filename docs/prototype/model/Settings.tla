Status: draft

------------------------------ MODULE Settings ------------------------------
(* Whose settings judge a change: its own, main's, or both?                 *)
(* One branch "b" is followed step by step. Every other change is one step  *)
(* that lands a tree judged afresh. A tree is a set of facts.               *)
(*   "gap"     code the normal setting refuses                              *)
(*   "loose"   the project's own setting that allows "gap"                  *)
(*   "old"     code the stricter setting refuses                            *)
(*   "strict"  the project's own setting that refuses "old"                 *)
CONSTANTS
  JudgeBy,    \* "own": the change's settings; "main": main's settings; "both"
  ProofHolds, \* "tree": a proof names the tree; "tree+settings": also main's settings
  UpToDate    \* TRUE: the branch merges only when it already holds all of main

Facts   == {"gap", "loose", "old", "strict"}
Options == {"loose", "strict"}
None    == [tree |-> {"none"}, set |-> {}]

VARIABLES main, base, tree, proof, slipped
vars == <<main, base, tree, proof, slipped>>

Set(t) == t \cap Options

Fails(t, s) == \/ "gap" \in t /\ "loose" \notin s
               \/ "old" \in t /\ "strict" \in s

Refused(t, m) == \/ JudgeBy \in {"own", "both"}  /\ Fails(t, Set(t))
                 \/ JudgeBy \in {"main", "both"} /\ Fails(t, Set(m))

Result == (main \ (base \ tree)) \cup (tree \ base)

Init == main = {"old"} /\ base = {"old"} /\ tree = {"old"} /\ proof = None /\ slipped = FALSE

Edit == \E f \in Facts :
          /\ tree' = IF f \in tree THEN tree \ {f} ELSE tree \cup {f}
          /\ UNCHANGED <<main, base, proof, slipped>>

Sync == /\ base # main
        /\ tree' = Result /\ base' = main
        /\ UNCHANGED <<main, proof, slipped>>

RunGate == /\ ~Refused(tree, base)
           /\ proof' = [tree |-> tree, set |-> Set(base)]
           /\ UNCHANGED <<main, base, tree, slipped>>

Land(t) == main' = t /\ slipped' = (slipped \/ Fails(t, Set(main)))

Merge == /\ tree # base
         /\ proof.tree = tree
         /\ ProofHolds = "tree+settings" => proof.set = Set(base)
         /\ UpToDate => base = main
         /\ Land(Result)
         /\ base' = Result /\ tree' = Result /\ UNCHANGED proof

Other == \E t \in SUBSET Facts : /\ t # main /\ ~Refused(t, main)
                                 /\ Land(t) /\ UNCHANGED <<base, tree, proof>>

Next == Edit \/ Sync \/ RunGate \/ Merge \/ Other
Spec == Init /\ [][Next]_vars

\* promise 1: main passes the gate under its own settings
MainPasses == ~Fails(main, Set(main))
\* promise 2: no change lands that main's settings refused when it landed
NoneSlipped == ~slipped

\* not promises: control runs that must be violated
NeverLoosened  == ~({"gap", "loose"} \subseteq main)
NeverTightened == ~("strict" \in main)
=============================================================================
