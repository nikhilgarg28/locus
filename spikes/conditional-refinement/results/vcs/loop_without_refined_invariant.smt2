; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Trace 0)
(declare-fun run (State Trace) State)
(declare-fun prefix () Trace)
(declare-fun s0 () State)
(declare-fun s2 () State)
(assert
 (let (($x127 (= s2 (run s0 prefix))))
(not $x127)))
(check-sat)
