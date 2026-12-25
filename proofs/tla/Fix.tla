-------------------------------- MODULE Fix --------------------------------
\* R12: report, fix, report again, on computers that may hold different releases of
\* dod. The rule file holds the standard's block of one release. A newer release may
\* come out at any time. Some computers update when they get to it, and the others never do.
\* Some have no network, and cannot learn which release is the newest.
EXTENDS Naturals

CONSTANTS
  Computers,
  Updating,   \* the computers that do update in the end
  Offline,    \* the computers that cannot ask for the newest release
  RefuseOld   \* TRUE is the design; FALSE lets an older dod ask for its own block

VARIABLES latest, has, block, covered
vars == <<latest, has, block, covered>>

\* block 0 is a block somebody trimmed
Init == latest = 1 /\ has = [c \in Computers |-> 1] /\ block = 0 /\ covered = FALSE

Release == latest = 1 /\ latest' = 2 /\ UNCHANGED <<has, block, covered>>

Update(c) == has[c] < latest /\ has' = [has EXCEPT ![c] = latest] /\ UNCHANGED <<latest, block, covered>>

\* An offline dod still judges, so it may ask for tests, but never for a block.
Current(c) == RefuseOld => (c \in Offline \/ has[c] = latest)
Knows(c)   == RefuseOld => (c \notin Offline /\ has[c] = latest)

WriteBlock(c) == Knows(c) /\ block # has[c] /\ block' = has[c] /\ UNCHANGED <<latest, has, covered>>

AddTests(c) == Current(c) /\ ~covered /\ covered' = TRUE /\ UNCHANGED <<latest, has, block>>

Next == Release \/ \E c \in Computers : Update(c) \/ WriteBlock(c) \/ AddTests(c)
Fair == /\ \A c \in Updating : WF_vars(Update(c))
        /\ \A c \in Computers : WF_vars(WriteBlock(c)) /\ WF_vars(AddTests(c))

Spec == Init /\ [][Next]_vars /\ Fair

\* The fixing ends with the newest release's block and the tests written.
R12 == <>[](block = latest /\ covered)
=============================================================================
