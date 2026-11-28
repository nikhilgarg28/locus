; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Event 0)
(declare-fun step (State Event) State)
(declare-fun e1 () Event)
(declare-fun s0 () State)
(declare-fun unknown () State)
(assert
 (let ((?x95 (step s0 e1)))
(let (($x213 (= unknown ?x95)))
(not $x213))))
(check-sat)
