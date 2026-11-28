; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Trace 0)
(declare-fun start_b () State)
(declare-fun start_a () State)
(declare-fun finish (State) Int)
(declare-fun run (State Trace) State)
(declare-fun trace_b () Trace)
(declare-fun trace_a () Trace)
(assert
 (= start_a start_b))
(assert
 (let ((?x172 (finish (run start_b trace_b))))
(let (($x161 (= (finish (run start_a trace_a)) ?x172)))
(not $x161))))
(check-sat)
