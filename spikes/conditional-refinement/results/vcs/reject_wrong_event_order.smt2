; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Event 0)
(declare-fun step (State Event) State)
(declare-fun e1 () Event)
(declare-fun s0 () State)
(declare-fun s1 () State)
(declare-fun e2 () Event)
(declare-fun s2 () State)
(assert
 (let ((?x95 (step s0 e1)))
 (= s1 ?x95)))
(assert
 (= s2 (step s1 e2)))
(assert
 (let ((?x158 (step (step s0 e2) e1)))
(let (($x217 (= s2 ?x158)))
(not $x217))))
(check-sat)
