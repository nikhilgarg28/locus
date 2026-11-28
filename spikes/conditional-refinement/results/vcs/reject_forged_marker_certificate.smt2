; benchmark generated from python API
(set-info :status unknown)
(declare-fun source_result () Int)
(assert
 (= source_result 500))
(assert
 (let (($x11 (< source_result 4)))
(not $x11)))
(check-sat)
