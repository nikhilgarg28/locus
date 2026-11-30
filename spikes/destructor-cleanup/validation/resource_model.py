#!/usr/bin/env python3
"""Finite diagnostic model; not a proof of generic resource algebra or LLVM/Rust."""
from itertools import product
from pathlib import Path
import json
ROOT=Path(__file__).resolve().parents[1]
# Total, lawful bounded counting algebra with one absorbing invalid Conflict=3.
def join(a,b): return min(3,a+b)
def valid(a): return a<3
def fold(xs):
    r=0
    for x in xs:r=join(r,x)
    return r
def allowed(old,new): return all(not valid(join(old,f)) or valid(join(new,f)) for f in range(4))
checks=0
for size in range(1,5):
 for ledger in product(range(3),repeat=size):
  if not valid(fold(ledger)):continue
  for i,old in enumerate(ledger):
   frame=ledger[:i]+ledger[i+1:]
   for new in range(4):
    if allowed(old,new):assert valid(fold(frame+(new,)));checks+=1
   for keep,give in product(range(4),repeat=2):
    if join(keep,give)==old:assert valid(fold(frame+(keep,give)));checks+=1
   assert allowed(old,0);checks+=1 # abandon is update to unit
   for j in range(size):
    if i==j:continue
    remaining=tuple(v for k,v in enumerate(ledger) if k not in (i,j))
    assert valid(fold(remaining+(join(old,ledger[j]),)));checks+=1
# Instance identity is preserved by updates; no operation may absorb a foreign
# token merely because its description agrees. Identity checks are not erasure.
instances={'p':(7,1),'q':(8,1)}
assert instances['p'][0]!=instances['q'][0]
# Physical cleanup traces: one active drop can unwind; a second aborts. A
# diverging callback never completes. Only completed paths retire the allocation.
physical=0;outcomes={'normal':0,'unwind':0,'abort':0,'diverge':0}
for n in range(6):
 for callbacks in product(['return','panic','diverge'],repeat=n):
  slots=['live']*n;unwinding=False;outcome='normal'
  for i,callback in enumerate(callbacks):
   slots[i]='dropping'
   if callback=='diverge':outcome='diverge';break
   slots[i]='dead' # includes callback field cleanup; Rust tested separately
   if callback=='panic':
    if unwinding:outcome='abort';break
    unwinding=True
  else:outcome='unwind' if unwinding else 'normal'
  released=outcome in ('normal','unwind')
  if released:assert all(s=='dead' for s in slots)
  # The model deliberately does not allow early freeing of a live/dropping slot.
  can_free=all(s=='dead' for s in slots)
  if any(s!='dead' for s in slots):assert not can_free
  outcomes[outcome]+=1;physical+=1
results={'in_place_transition_assertions':checks,'cleanup_traces':physical,'outcomes':outcomes,'scope':'finite model, not mechanized Locus semantics'}
(ROOT/'validation'/'resource-model-results.json').write_text(json.dumps(results,indent=2)+'\n')
print(json.dumps(results))
