----------------------------- MODULE Dispatch ------------------------------
CONSTANT FairServe
VARIABLE phase

Init == phase = "Idle"
Request == /\ phase = "Idle"
           /\ phase' = "Waiting"
Enable  == /\ phase = "Waiting"
           /\ phase' = "Ready"
Serve   == /\ phase = "Ready"
           /\ phase' = "Idle"
Next == Request \/ Enable \/ Serve

\* Requests are optional. Enable must eventually run if continuously enabled.
\* The experiment toggles whether continuously enabled service must run.
Spec == /\ Init /\ [][Next]_phase
        /\ WF_phase(Enable)
        /\ IF FairServe THEN WF_phase(Serve) ELSE TRUE
Clears == (phase # "Idle") ~> (phase = "Idle")
=============================================================================
