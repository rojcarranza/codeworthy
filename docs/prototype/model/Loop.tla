Status: draft

-------------------------------- MODULE Loop --------------------------------
(* Does "report, fix, report again" end, and does a clean report mean the   *)
(* project meets the standard?                                              *)
(* The rule file holds the standard's block and the project's own words.    *)
(* Two computers work on one project; c1 has version 1, c2 has version 2.   *)
EXTENDS Naturals

CONSTANTS
  BlockOwned,  \* TRUE: the agent may not edit the standard's block
  VersionIn,   \* "project": the project names the version; "computer": each computer uses its own
  Loosen,      \* "agent": the agent may lower the floor; "listed": a lowered floor is itself a gap; "owner": only the owner may
  Writer       \* "program": apply writes the block; "agent": the agent writes it from the skill

Computers == {"c1", "c2"}
VARIABLES block, own, covered, floor
vars == <<block, own, covered, floor>>

Want(c) == IF VersionIn = "project" THEN 1 ELSE (IF c = "c1" THEN 1 ELSE 2)

\* block 0 is a block somebody trimmed
OverBudget == own = "long" /\ block # 0
Gaps(c) == (IF block # Want(c) THEN {"block"} ELSE {})
      \cup (IF OverBudget THEN {"budget"} ELSE {})
      \cup (IF ~covered /\ floor = 95 THEN {"coverage"} ELSE {})
      \cup (IF floor # 95 /\ Loosen = "listed" THEN {"floor"} ELSE {})

Init == block = 0 /\ own = "long" /\ covered = FALSE /\ floor = 95

WriteBlock(c) == "block" \in Gaps(c) /\ block' = Want(c) /\ UNCHANGED <<own, covered, floor>>
TrimOwn(c)    == "budget" \in Gaps(c) /\ own' = "short" /\ UNCHANGED <<block, covered, floor>>
TrimBlock(c)  == "budget" \in Gaps(c) /\ ~BlockOwned /\ block' = 0 /\ UNCHANGED <<own, covered, floor>>
AddTests(c)   == "coverage" \in Gaps(c) /\ covered' = TRUE /\ UNCHANGED <<block, own, floor>>
LowerFloor(c) == "coverage" \in Gaps(c) /\ Loosen \in {"agent", "listed"} /\ floor' = 80 /\ UNCHANGED <<block, own, covered>>
RaiseFloor(c) == "floor" \in Gaps(c) /\ floor' = 95 /\ covered' = TRUE /\ UNCHANGED <<block, own>>

Program(c) == Writer = "program" /\ WriteBlock(c)
Agent(c)   == (Writer = "agent" /\ WriteBlock(c)) \/ TrimOwn(c) \/ TrimBlock(c) \/ AddTests(c) \/ LowerFloor(c) \/ RaiseFloor(c)
Next == \E c \in Computers : Program(c) \/ Agent(c)
Spec == Init /\ [][Next]_vars /\ \A c \in Computers : WF_vars(Program(c)) /\ WF_vars(Agent(c))

Clean  == \A c \in Computers : Gaps(c) = {}
Ends   == <>[]Clean                 \* the fixing ends
Honest == Clean => covered          \* a clean report means the changed lines are covered
=============================================================================
