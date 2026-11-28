; benchmark generated from python API
(set-info :status unknown)
(declare-sort State 0)
(declare-sort Event 0)
(declare-fun step (State Event) State)
(declare-fun e2 () Event)
(declare-fun unknown () State)
(declare-fun recovered () State)
(assert
 (= recovered (step unknown e2)))
(assert
 (let (($x16 (= recovered (step unknown e2))))
(not $x16)))
(check-sat)
