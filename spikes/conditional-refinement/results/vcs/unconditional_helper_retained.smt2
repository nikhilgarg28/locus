; benchmark generated from python API
(set-info :status unknown)
(declare-fun source_result () Int)
(declare-fun unconditional_helper_result () Int)
(assert
 (>= source_result 0))
(assert
 (< source_result 4294967296))
(assert
 (>= unconditional_helper_result 0))
(assert
 (< unconditional_helper_result 4))
(assert
 (let (($x65 (< unconditional_helper_result 4)))
(not $x65)))
(check-sat)
