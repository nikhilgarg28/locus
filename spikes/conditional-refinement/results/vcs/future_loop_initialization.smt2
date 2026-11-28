; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Trace 0)
(declare-fun s0 () State)
(declare-fun run (State Trace) State)
(declare-fun empty () Trace)
(assert
 (let ((?x181 (run s0 empty)))
 (= ?x181 s0)))
(assert
 (let ((?x181 (run s0 empty)))
(let (($x44 (= s0 ?x181)))
(not $x44))))
(check-sat)
