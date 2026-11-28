; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Trace 0)
(declare-fun run (State Trace) State)
(declare-fun prefix () Trace)
(declare-fun s0 () State)
(declare-fun s2 () State)
(assert
 (= s2 (run s0 prefix)))
(assert
 (let (($x244 (= s2 (run s0 prefix))))
(not $x244)))
(check-sat)
