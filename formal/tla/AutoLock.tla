-------------------------- MODULE AutoLock --------------------------
EXTENDS Naturals, TLC
CONSTANTS Vaults, Limit, Legacy, Quiet, Recheck
VARIABLES s, premature
vars == <<s, premature>>
Init == /\ s = [v \in Vaults |-> [core |-> FALSE, gui |-> FALSE,
                                  age |-> 0, pending |-> FALSE]]
        /\ premature = FALSE
\* PIN and Hello are successful authentication abstractions, not verifiers.
Unlock(v, hello) ==
    /\ ~s[v].core
    /\ s' = [s EXCEPT ![v].core = TRUE,
                     ![v].gui = IF hello /\ Legacy THEN FALSE ELSE TRUE,
                     ![v].age = 0]
    /\ UNCHANGED premature
FailOrCancel == UNCHANGED vars
Activity(v) ==
    /\ ~Quiet /\ s[v].core
    /\ s' = [s EXCEPT ![v].age = 0]
    /\ UNCHANGED premature
Tick(v) ==
    /\ s[v].core /\ s[v].age < Limit
    /\ s' = [s EXCEPT ![v].age = @ + 1]
    /\ UNCHANGED premature
Check(v) ==
    /\ (IF Legacy THEN s[v].gui ELSE s[v].core)
    /\ s[v].age = Limit /\ ~s[v].pending
    /\ s' = [s EXCEPT ![v].pending = TRUE]
    /\ UNCHANGED premature
\* The Rust checker checks and then awaits lock: these are separate steps.
Commit(v) ==
    /\ s[v].pending
    /\ (~Recheck \/ (s[v].core /\ s[v].age = Limit))
    /\ premature' = (premature \/ (s[v].core /\ s[v].age < Limit))
    /\ s' = [s EXCEPT ![v].core = FALSE, ![v].gui = FALSE,
                     ![v].age = 0, ![v].pending = FALSE]
ManualLock(v) ==
    /\ ~Quiet /\ s[v].core
    /\ s' = [s EXCEPT ![v].core = FALSE, ![v].gui = FALSE, ![v].age = 0]
    /\ UNCHANGED premature
Next == FailOrCancel \/ \E v \in Vaults :
    Unlock(v, FALSE) \/ Unlock(v, TRUE) \/ Activity(v) \/ Tick(v)
    \/ Check(v) \/ Commit(v) \/ ManualLock(v)
Spec == Init /\ [][Next]_vars /\
    \A v \in Vaults : WF_vars(Tick(v)) /\ WF_vars(Check(v)) /\ WF_vars(Commit(v))
TypeOK == /\ s \in [Vaults -> [core : BOOLEAN, gui : BOOLEAN,
                                age : 0..Limit, pending : BOOLEAN]]
          /\ premature \in BOOLEAN
\* Quiet excludes activity/manual locking, but allows arbitrary re-unlocks.
EventuallyLocks == \A v \in Vaults : s[v].core ~> ~s[v].core
NoPrematureLock == ~premature
\* Each transition can change at most one vault (including its timer).
Isolation == [][\E v \in Vaults :
    \A other \in Vaults \ {v} : s'[other] = s[other]]_vars
=====================================================================
