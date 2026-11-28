; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Event 0)
(declare-fun step (State Event) State)
(declare-fun e2 () Event)
(declare-fun e1 () Event)
(declare-fun s0 () State)
(declare-fun s2 () State)
(assert
 (let (($x111 (= s2 (step (step s0 e1) e2))))
(not $x111)))
(check-sat)
