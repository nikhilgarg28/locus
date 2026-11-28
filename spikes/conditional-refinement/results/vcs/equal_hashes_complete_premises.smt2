; benchmark generated from python API
(set-info :status unknown)
(declare-sort Trace 0)
(declare-sort State 0)
(declare-fun trace_b () Trace)
(declare-fun trace_a () Trace)
(declare-fun start_b () State)
(declare-fun start_a () State)
(declare-fun finish (State) Int)
(declare-fun run (State Trace) State)
(assert
 (= trace_a trace_b))
(assert
 (= start_a start_b))
(assert
 (let (($x161 (= (finish (run start_a trace_a)) (finish (run start_b trace_b)))))
(not $x161)))
(check-sat)
