#!/usr/bin/env python3
"""Candidate terminal-phase transfer rules over MANUALLY AUTHORED abstract IR.
Not a Locus parser/typechecker, not proof checking, not a Rust MIR implementation.
"""
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
CASES=[
 ('whole_before_cleanup','accept',['whole','mut_field','field_fact']),
 ('entry_fact_after_cleanup','accept',['entry_fact','mut_field','entry_fact']),
 ('new_cleanup_fact','accept',['mut_field','cleanup_fact','field_fact']),
 ('snapshot_after_cleanup','reject',['mut_field','snap_parent']),
 ('model_after_cleanup','reject',['mut_field','model_parent']),
 ('pass_whole_after_cleanup','reject',['mut_field','whole']),
 ('type_fact_after_cleanup','reject',['mut_field','type_fact']),
 ('final_parent_after_cleanup','reject',['mut_field','final_parent']),
 ('alias_access_starts_cleanup','reject',['borrow_alias_mut','whole']),
 ('whole_alias_after_cleanup','reject',['whole','mut_field','snap_parent']),
 ('captured_reference','reject',['mut_field','whole']),
 ('unrelated_field_starts_cleanup','reject',['mut_field','whole']),
 ('branch_join','reject',[{'if':[['mut_field'],[]]},'whole']),
 ('loop_backedge','reject',[{'loop':['whole','mut_field']}]),
 ('loop_fields','accept',[{'loop':['mut_field','field_fact']}]),
 ('nested_field_invariant','reject',['mut_field','invalidate_child']),
 ('ordinary_snapshot_of_field','accept',['mut_field','field_fact']),
 ('free_initialized','reject',['mut_field','free_live_slot']),
]
WHOLE={'whole','snap_parent','model_parent','type_fact','final_parent'}
MUTATE={'mut_field','borrow_alias_mut','move_field','drop_field'}
class Rejected(Exception): pass
def check(ops,states=frozenset({'entry'})):
 states=set(states)
 for op in ops:
  if isinstance(op,dict) and 'if' in op:
   states=check(op['if'][0],states)|check(op['if'][1],states)
  elif isinstance(op,dict) and 'loop' in op:
   loop_entry=set(states)
   while True:
    next_states=loop_entry|check(op['loop'],loop_entry)
    if next_states==loop_entry:break
    loop_entry=next_states
   states=next_states
  elif op in WHOLE:
   if 'terminal' in states:raise Rejected('whole-owner observation may occur after destructive access')
  elif op in MUTATE:states={'terminal'}
  elif op in {'invalidate_child','free_live_slot'}:raise Rejected('field/physical obligation is not suspended with parent')
  elif op not in {'entry_fact','cleanup_fact','field_fact'}:raise ValueError(op)
 return states
results=[]
for name,expected,ops in CASES:
 try:check(ops);outcome='accept';reason=''
 except Rejected as e:outcome='reject';reason=str(e)
 assert outcome==expected,(name,outcome,expected)
 assert (ROOT/'locus'/'cases'/(name+'.lc')).exists()
 results.append(dict(name=name,expected=expected,predicted=outcome,reason=reason,ir=ops))
(ROOT/'validation'/'phase-results.json').write_text(json.dumps({'scope':__doc__,'cases':results},indent=2)+'\n')
print(f'{len(results)} hand-authored terminal-phase IR cases match the candidate rule; Locus source not checked')
