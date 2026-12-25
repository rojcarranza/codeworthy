------------------------------ MODULE Systems ------------------------------
\* R11: the one required check of a project that names more than one system. Each
\* system runs the gate in a job of its own. A job may pass, fail, be skipped or be
\* cancelled, may run again, and may report late, after a newer commit was pushed.
\* The joining job reads the results and answers for the commit at the head.
EXTENDS Naturals

CONSTANTS
  Systems,    \* the systems the project names
  Commits,    \* how many commits are pushed: the size of this check
  AskEach     \* TRUE is the design; FALSE passes whenever no result says it failed

Results == {"none", "passed", "failed", "skipped", "cancelled"}

VARIABLES head, result, check
vars == <<head, result, check>>

Init == /\ head = 1
        /\ result = [c \in 1..Commits, s \in Systems |-> "none"]
        /\ check = [c \in 1..Commits |-> "none"]

Push == head < Commits /\ head' = head + 1 /\ UNCHANGED <<result, check>>

\* Any pushed commit's job may report, so an old one can arrive late. A rerun replaces
\* a result, and the joining job then has to answer again.
Report(c, s, r) == /\ c <= head
                   /\ result[c, s] # r
                   /\ result' = [result EXCEPT ![c, s] = r]
                   /\ check' = [check EXCEPT ![c] = "none"]
                   /\ UNCHANGED head

Judge(c) == IF AskEach THEN \A s \in Systems : result[c, s] = "passed"
            ELSE \A s \in Systems : result[c, s] # "failed"

Join == /\ check' = [check EXCEPT ![head] = IF Judge(head) THEN "passed" ELSE "failed"]
        /\ UNCHANGED <<head, result>>

Next == \/ Push \/ Join
        \/ \E c \in 1..Commits, s \in Systems, r \in Results \ {"none"} : Report(c, s, r)
Spec == Init /\ [][Next]_vars

R11 == \A c \in 1..Commits :
         check[c] = "passed" => \A s \in Systems : result[c, s] = "passed"
=============================================================================
