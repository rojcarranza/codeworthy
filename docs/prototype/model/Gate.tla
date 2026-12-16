Status: draft

-------------------------------- MODULE Gate --------------------------------
(* Does main only ever hold a tree that passes the gate?                    *)
(* Two branches, each on its own computer. A tree is a set of facts.        *)
(*   "a", "b"  each branch's own work; together they fail without "fix"     *)
(*   "bug"     fails the gate on its own                                    *)
(*   "old"     code that version 2 of the rules or tools refuses            *)
(*   "v2"      the project's own pin to version 2                           *)
EXTENDS Naturals, FiniteSets

CONSTANTS
  Host,       \* "none": the host runs nothing; "head": the host runs the branch; "merged": the host runs the merge result
  UpToDate,   \* TRUE: a branch merges only when it already holds all of main
  Guard,      \* TRUE: nobody can push without a proof
  VersionIn   \* "project": the tree names its version; "computer": each computer has its own

Branches == {"a", "b"}
None     == {"none"}

VARIABLES main, base, tree, proofs, pushed, seen, merged, inst
vars == <<main, base, tree, proofs, pushed, seen, merged, inst>>

Version(t, where) == IF VersionIn = "project" THEN (IF "v2" \in t THEN 2 ELSE 1) ELSE inst[where]

Fails(t, v) == \/ "bug" \in t
               \/ {"a", "b"} \subseteq t /\ "fix" \notin t
               \/ v = 2 /\ "old" \in t

\* a three-way merge: what the branch removed goes, what it added comes
Result(b) == (main \ (base[b] \ pushed[b])) \cup (pushed[b] \ base[b])

Init == /\ main   = {"old"}
        /\ base   = [b \in Branches |-> {"old"}]
        /\ tree   = [b \in Branches |-> {"old"}]
        /\ proofs = {}
        /\ pushed = [b \in Branches |-> None]
        /\ seen   = [b \in Branches |-> None]
        /\ merged = [b \in Branches |-> FALSE]
        /\ inst   = [w \in Branches \cup {"host"} |-> 1]

SetTree(b, t) == /\ t # tree[b]
                 /\ tree' = [tree EXCEPT ![b] = t]
                 /\ UNCHANGED <<main, base, proofs, pushed, seen, merged, inst>>

Edit(b) == /\ ~merged[b]
           /\ \/ SetTree(b, tree[b] \cup {b})
              \/ SetTree(b, tree[b] \cup {"bug"})
              \/ SetTree(b, tree[b] \ {"bug"})
              \/ SetTree(b, tree[b] \ {"old"})
              \/ {"a", "b"} \subseteq tree[b] /\ SetTree(b, tree[b] \cup {"fix"})
              \/ VersionIn = "project" /\ SetTree(b, tree[b] \cup {"v2"})

Sync(b) == /\ ~merged[b] /\ base[b] # main
           /\ tree' = [tree EXCEPT ![b] = (main \ (base[b] \ tree[b])) \cup (tree[b] \ base[b])]
           /\ base' = [base EXCEPT ![b] = main]
           /\ pushed' = [pushed EXCEPT ![b] = None]
           /\ seen'   = [seen EXCEPT ![b] = None]
           /\ UNCHANGED <<main, proofs, merged, inst>>

RunGate(b) == /\ ~merged[b] /\ ~Fails(tree[b], Version(tree[b], b))
              /\ proofs' = proofs \cup {tree[b]}
              /\ UNCHANGED <<main, base, tree, pushed, seen, merged, inst>>

Push(b) == /\ ~merged[b] /\ b \in tree[b]
           /\ tree[b] \in proofs \/ ~Guard
           /\ pushed' = [pushed EXCEPT ![b] = tree[b]]
           /\ seen'   = [seen EXCEPT ![b] = None]
           /\ UNCHANGED <<main, base, tree, proofs, merged, inst>>

HostRun(b) == LET t == IF Host = "head" THEN pushed[b] ELSE Result(b) IN
              /\ Host # "none" /\ ~merged[b] /\ pushed[b] # None
              /\ ~Fails(t, Version(t, "host"))
              /\ seen' = [seen EXCEPT ![b] = t]
              /\ UNCHANGED <<main, base, tree, proofs, pushed, merged, inst>>

Merge(b) == /\ ~merged[b] /\ pushed[b] # None
            /\ Host = "head"   => seen[b] = pushed[b]
            /\ Host = "merged" => seen[b] = Result(b)
            /\ UpToDate        => base[b] = main
            /\ main'   = Result(b)
            /\ merged' = [merged EXCEPT ![b] = TRUE]
            /\ UNCHANGED <<base, tree, proofs, pushed, seen, inst>>

Upgrade(w) == /\ VersionIn = "computer" /\ inst[w] = 1
              /\ inst' = [inst EXCEPT ![w] = 2]
              /\ UNCHANGED <<main, base, tree, proofs, pushed, seen, merged>>

Next == \/ \E b \in Branches : Edit(b) \/ Sync(b) \/ RunGate(b) \/ Push(b) \/ HostRun(b) \/ Merge(b)
        \/ \E w \in Branches \cup {"host"} : Upgrade(w)
Spec == Init /\ [][Next]_vars

\* the promise: a fresh run of the gate on main passes, on every computer
MainPasses == \A w \in Branches \cup {"host"} : ~Fails(main, Version(main, w))

\* not a promise: used to show the model is not empty. It must be violated.
NeverBothMerged == ~(merged["a"] /\ merged["b"])
=============================================================================
