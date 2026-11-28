; benchmark generated from python API
(set-info :status unknown)
(declare-fun index () Int)
(declare-fun length () Int)
(assert
 (>= index 0))
(assert
 (> length 0))
(assert
 (let (($x197 (< index length)))
(not $x197)))
(check-sat)
