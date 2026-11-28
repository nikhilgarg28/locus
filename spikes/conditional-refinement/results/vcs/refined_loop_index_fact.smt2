; benchmark generated from python API
(set-info :status unknown)
(declare-fun index () Int)
(declare-fun length () Int)
(assert
 (>= index 0))
(assert
 (> length 0))
(assert
 (< index length))
(assert
 (let (($x43 (< index length)))
(not $x43)))
(check-sat)
