------------------------- MODULE KeyLifecycle -------------------------
EXTENDS Naturals
\* Two mutable rows. Each pair represents the normalized (app, key name).
\* "none" denotes both the missing and empty app. Secret tokens are opaque.
Ids == 1..2
Pairs == {<<"A","x">>, <<"B","x">>, <<"A","y">>, <<"none","x">>}
Secrets == {"s1","s2"}
Keep == "keep"
Empty == "-"
Seal(pair, secret) == [context |-> pair, value |-> secret]
Row(pair, secret, meta) == [names |-> pair, payload |-> Seal(pair,secret), meta |-> meta]
Edits == [id : Ids, names : Pairs, value : Secrets \cup {Keep}]
Idle == [id |-> 1, names |-> <<"A","x">>, value |-> Keep]

VARIABLES rows, gate, phase, edit, scratch, reply
vars == <<rows, gate, phase, edit, scratch, reply>>

Init ==
    /\ rows = <<Row(<<"A","x">>, "s1", FALSE), Row(<<"B","x">>, "s2", FALSE)>>
    /\ gate = "locked" /\ phase = "idle" /\ edit = Idle
    /\ scratch = Empty /\ reply = Empty

\* A writer waiting for the session guard stops admission of new edits.
ChangeGate ==
    /\ \/ /\ gate = "locked" /\ gate' = "open"
       \/ /\ gate = "open" /\ gate' = "closing"
       \/ /\ gate = "closing" /\ phase = "idle" /\ gate' = "locked"
    /\ UNCHANGED <<rows, phase, edit, scratch, reply>>

\* BEGIN IMMEDIATE serializes competing read-modify-write transactions.
Begin(e) ==
    /\ gate = "open" /\ phase = "idle"
    /\ phase' = "editing" /\ edit' = e /\ reply' = Empty
    /\ UNCHANGED <<rows, gate, scratch>>

Old == rows[edit.id]
Rename == edit.names # Old.names
Prepare ==
    /\ phase = "editing"
    /\ scratch' = IF edit.value # Keep THEN edit.value
                   ELSE IF Rename THEN Old.payload.value ELSE Empty
    /\ phase' = "prepared"
    /\ UNCHANGED <<rows, gate, edit, reply>>

Unique == \A j \in Ids \ {edit.id} : rows[j].names # edit.names
\* Toggle a metadata bit to make partial writes observable on every success.
Write ==
    LET payload == IF scratch = Empty THEN Old.payload ELSE Seal(edit.names, scratch)
    IN  /\ phase = "prepared" /\ Unique
        /\ rows' = [rows EXCEPT ![edit.id] =
                [names |-> edit.names, payload |-> payload, meta |-> ~Old.meta]]
        /\ reply' = "mask"

\* A duplicate, decryption error, or SQL failure may abort before commit.
Rollback ==
    /\ phase \in {"editing", "prepared"}
    /\ rows' = rows /\ reply' = "error"

Finish ==
    /\ (Write \/ Rollback)
    /\ phase' = "idle" /\ edit' = Idle /\ scratch' = Empty
    /\ UNCHANGED gate

Next == ChangeGate \/ (\E e \in Edits : Begin(e)) \/ Prepare \/ Finish
Spec == Init /\ [][Next]_vars

TypeOK ==
    /\ gate \in {"open","closing","locked"}
    /\ phase \in {"idle","editing","prepared"} /\ edit \in Edits
    /\ scratch \in Secrets \cup {Empty}
    /\ reply \in Secrets \cup {Empty,"mask","error"}
    /\ rows \in [Ids -> [names : Pairs, meta : BOOLEAN,
                         payload : [context : Pairs, value : Secrets]]]
NoPlaintextExposure == reply \notin Secrets
MinimalPlaintext ==
    /\ (phase # "prepared" => scratch = Empty)
    /\ (phase = "prepared" /\ edit.value = Keep /\ ~Rename => scratch = Empty)
EncryptionContextConsistency == \A i \in Ids : rows[i].names = rows[i].payload.context
CompositeUniqueness == \A i,j \in Ids : i # j => rows[i].names # rows[j].names
NoWriteAfterLock == [][rows # rows' => gate # "locked" /\ gate' # "locked"]_vars
LockExclusion == gate = "locked" => phase = "idle"
NoSecretLoss == [][\A i \in Ids :
    (edit.value = Keep \/ edit.id # i) => rows'[i].payload.value = rows[i].payload.value]_vars
\* Independently specify the entire expected row and the unchanged bystander.
AtomicUpdate ==
    [][LET secret == IF edit.value = Keep THEN Old.payload.value ELSE edit.value
           expected == Row(edit.names, secret, ~Old.meta)
       IN IF phase # "idle" /\ phase' = "idle" /\ reply' = "mask"
          THEN phase = "prepared" /\ rows' = [rows EXCEPT ![edit.id] = expected]
          ELSE rows' = rows]_vars
=======================================================================
