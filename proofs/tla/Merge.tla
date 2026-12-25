------------------------------- MODULE Merge -------------------------------
\* R10: what reaches main. One branch "b" is followed step by step, and every other
\* change is one step that lands a tree judged afresh. A tree is a set of facts:
\*   "gap"     code the normal setting refuses
\*   "loose"   the project's own setting that allows "gap"
\*   "old"     code the stricter setting refuses
\*   "strict"  the project's own setting that refuses "old"
\* The host requires the gate's pass on the branch's newest commit. dod judges that
\* commit under main's settings and its own, and refuses a branch that lacks part of main.
EXTENDS Naturals

CONSTANTS
  UpToDate   \* TRUE is the design; FALSE lets a branch that lacks part of main pass

Facts == {"gap", "loose", "old", "strict"}
None  == {"none"}

VARIABLES main, base, tree, passed, slipped
vars == <<main, base, tree, passed, slipped>>

Set(t) == t \cap {"loose", "strict"}

Fails(t, s) == \/ "gap" \in t /\ "loose" \notin s
               \/ "old" \in t /\ "strict" \in s

\* what the branch removed goes, what it added comes
Result == (main \ (base \ tree)) \cup (tree \ base)

Init == main = {"old"} /\ base = {"old"} /\ tree = {"old"} /\ passed = None /\ slipped = FALSE

\* A new commit has no pass yet.
Edit == \E f \in Facts :
          /\ tree' = IF f \in tree THEN tree \ {f} ELSE tree \cup {f}
          /\ passed' = None
          /\ UNCHANGED <<main, base, slipped>>

Sync == /\ base # main
        /\ tree' = Result /\ base' = main /\ passed' = None
        /\ UNCHANGED <<main, slipped>>

Gate == /\ UpToDate => base = main
        /\ ~Fails(tree, Set(tree)) /\ ~Fails(tree, Set(base))
        /\ passed' = tree
        /\ UNCHANGED <<main, base, tree, slipped>>

Land(t) == main' = t /\ slipped' = (slipped \/ Fails(t, Set(main)))

\* The host asks for a pass on the newest commit, and for a branch that holds all of
\* main only through the gate that reported that pass.
Merge == /\ tree # base /\ passed = tree
         /\ Land(Result)
         /\ base' = Result /\ tree' = Result /\ passed' = None

\* The host's own up-to-date rule makes a branch that fell behind run the gate again.
Other == \E t \in SUBSET Facts :
           /\ t # main /\ ~Fails(t, Set(main)) /\ ~Fails(t, Set(t))
           /\ Land(t)
           /\ passed' = IF UpToDate THEN None ELSE passed
           /\ UNCHANGED <<base, tree>>

Next == Edit \/ Sync \/ Gate \/ Merge \/ Other
Spec == Init /\ [][Next]_vars

R10 == /\ ~Fails(main, Set(main))
       /\ ~slipped
=============================================================================
