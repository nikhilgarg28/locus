; benchmark generated from python API
(set-info :status unknown)
(declare-fun source_result () Int)
(assert
 (>= source_result 0))
(assert
 (< source_result 4294967296))
(assert
 (> source_result 0))
(assert
 (< source_result 4))
(assert
 (let (($x123 (> source_result 0)))
(not $x123)))
(check-sat)
