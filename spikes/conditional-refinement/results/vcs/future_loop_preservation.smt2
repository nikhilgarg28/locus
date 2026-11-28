; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Trace 0)
(declare-fun run (State Trace) State)
(declare-fun prefix () Trace)
(declare-fun s0 () State)
(declare-fun s1 () State)
(declare-fun child () Trace)
(declare-fun s2 () State)
(declare-fun concat (Trace Trace) Trace)
(assert
 (let ((?x173 (run s0 prefix)))
 (= s1 ?x173)))
(assert
 (= s2 (run s1 child)))
(assert
 (let ((?x173 (run s0 prefix)))
 (let ((?x146 (run ?x173 child)))
 (let ((?x111 (run s0 (concat prefix child))))
 (= ?x111 ?x146)))))
(assert
 (let ((?x111 (run s0 (concat prefix child))))
(let (($x197 (= s2 ?x111)))
(not $x197))))
(check-sat)
