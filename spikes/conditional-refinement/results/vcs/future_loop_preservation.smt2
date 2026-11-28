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
 (let ((?x235 (run s0 prefix)))
 (= s1 ?x235)))
(assert
 (= s2 (run s1 child)))
(assert
 (let ((?x235 (run s0 prefix)))
 (let ((?x111 (run ?x235 child)))
 (let ((?x146 (run s0 (concat prefix child))))
 (= ?x146 ?x111)))))
(assert
 (let ((?x146 (run s0 (concat prefix child))))
(let (($x19 (= s2 ?x146)))
(not $x19))))
(check-sat)
