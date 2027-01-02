---------------------------- MODULE Updater ---------------------------
EXTENDS Naturals, FiniteSets

Clients == {"first","second"}
Current == 1
None == 0
Versions == 0..3
Phases == {"idle","download","verified","locked","handoff"}
VARIABLES offer, consent, phase, signed, unlocked
vars == <<offer, consent, phase, signed, unlocked>>
Active == {c \in Clients : phase[c] # "idle"}
Installing == {c \in Clients : phase[c] = "handoff"}

Init ==
    /\ offer = None /\ consent = [c \in Clients |-> None]
    /\ phase = [c \in Clients |-> "idle"]
    /\ signed = [c \in Clients |-> None]
    /\ unlocked \in BOOLEAN

\* A failed check, ineligible target or non-stable release clears the offer.
\* Previously displayed confirmations may become stale during another check.
Check(v, eligible) ==
    /\ Active = {}
    /\ offer' = IF eligible /\ v > Current THEN v ELSE None
    /\ UNCHANGED <<consent,phase,signed,unlocked>>

Respond(c, accept) ==
    /\ phase[c] = "idle" /\ offer # None /\ Installing = {}
    /\ consent' = [consent EXCEPT ![c] = IF accept THEN offer ELSE None]
    /\ UNCHANGED <<offer,phase,signed,unlocked>>

\* The native offer mutex is held across download, verification and install.
Start(c) ==
    /\ Active = {} /\ offer # None /\ consent[c] = offer
    /\ phase' = [phase EXCEPT ![c] = "download"]
    /\ UNCHANGED <<offer,consent,signed,unlocked>>

\* None represents rejected bytes. A valid signature for another version
\* must not authorize installing the offered version.
Verify(c, version) ==
    /\ phase[c] = "download"
    /\ IF version = offer /\ version # None
       THEN /\ phase' = [phase EXCEPT ![c] = "verified"]
            /\ signed' = [signed EXCEPT ![c] = version]
            /\ UNCHANGED consent
       ELSE /\ phase' = [phase EXCEPT ![c] = "idle"]
            /\ consent' = [consent EXCEPT ![c] = None]
            /\ UNCHANGED signed
    /\ UNCHANGED <<offer,unlocked>>

Lock(c) ==
    /\ phase[c] = "verified"
    /\ unlocked' = FALSE /\ phase' = [phase EXCEPT ![c] = "locked"]
    /\ UNCHANGED <<offer,consent,signed>>

\* A concurrent unlock can win between lock() and begin_transition().
ChangeSession ==
    /\ Installing = {} /\ unlocked' = ~unlocked
    /\ UNCHANGED <<offer,consent,phase,signed>>

Handoff(c) ==
    /\ phase[c] = "locked" /\ ~unlocked
    /\ phase' = [phase EXCEPT ![c] = "handoff"]
    /\ UNCHANGED <<offer,consent,signed,unlocked>>

\* Download failure, lock error, reopened vault or installer error.
Fail(c) ==
    /\ phase[c] \in {"download","verified","locked"}
    /\ phase' = [phase EXCEPT ![c] = "idle"]
    /\ signed' = [signed EXCEPT ![c] = None]
    /\ consent' = [consent EXCEPT ![c] = None]
    /\ UNCHANGED <<offer,unlocked>>

Next ==
    \/ \E v \in Versions, eligible \in BOOLEAN : Check(v, eligible)
    \/ \E c \in Clients :
        \/ \E accept \in BOOLEAN : Respond(c,accept)
        \/ Start(c) \/ Lock(c) \/ Handoff(c) \/ Fail(c)
        \/ \E v \in Versions : Verify(c,v)
    \/ ChangeSession
    \/ Installing # {} /\ UNCHANGED vars

Spec == Init /\ [][Next]_vars
TypeOK ==
    /\ offer \in Versions /\ unlocked \in BOOLEAN
    /\ consent \in [Clients -> Versions] /\ signed \in [Clients -> Versions]
    /\ phase \in [Clients -> Phases]
NoInstallWithoutConsent == \A c \in Active : consent[c] # None /\ consent[c] = offer
NoUnverifiedInstall == \A c \in Installing : signed[c] # None /\ signed[c] = offer
NoDowngrade == \A c \in Active : offer > Current
LockBeforeInstall == Installing # {} => ~unlocked
NoConcurrentInstall == Cardinality(Active) <= 1
=======================================================================
