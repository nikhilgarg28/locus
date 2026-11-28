; benchmark generated from python API
(set-info :status unknown)
(declare-fun source_result () Int)
(assert
 (>= source_result 0))
(assert
 (< source_result 4294967296))
(assert
 (< source_result 4))
(assert
 (let (($x11 (< source_result 4)))
(not $x11)))
(check-sat)
