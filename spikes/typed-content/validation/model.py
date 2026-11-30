#!/usr/bin/env python3
"""Diagnostic frozen-data and strict-positivity model. No Locus frontend/kernel.
Type expressions/alias metadata below are hand authored. Rust tests separately
cover the erased carrier; neither model checks the Locus source files.
"""
from dataclasses import dataclass
from itertools import product
from pathlib import Path
import json
ROOT=Path(__file__).resolve().parents[1]
class Rejected(Exception):pass
def need(p,why):
 if not p:raise Rejected(why)
def rejects(f):
 try:f()
 except Rejected:return
 raise AssertionError('expected rejection')

@dataclass(frozen=True)
class Frozen:
 instance:int
 slots:tuple

# Functions have explicit immutable environments, never a lookup through a name.
@dataclass(frozen=True)
class Const:
 n:int
 def call(self,i):return self.n
@dataclass(frozen=True)
class ReadSavedNumber:
 saved:Frozen
 offset:int
 def call(self,i):
  need(0<=i<len(self.saved.slots) and self.saved.slots[i] is not None,'bounds/initialization')
  return self.saved.slots[i]+self.offset
@dataclass(frozen=True)
class CallSavedFunction:
 saved:Frozen
 index:int
 offset:int
 def call(self,i):return self.saved.slots[self.index].call(i)+self.offset

class Region:
 def __init__(self,identity,capacity,observed=True):
  self.identity=identity;self.values=[None]*capacity
  self.shape=[False]*capacity;self.live=True;self.observed=observed;self.loan=None
 def available(self):need(self.live and self.loan is None,'retired or suspended owner')
 def freeze(self):
  self.available();need(self.observed,'missing observation evidence')
  return Frozen(self.identity,tuple(self.values))
 def write(self,i,x):
  self.available();need(not self.shape[i] and x is not None,'vacant slot/value required')
  self.values[i]=x;self.shape[i]=True
 def take(self,i):
  self.available();need(self.shape[i],'initialized slot required')
  x=self.values[i];self.values[i]=None;self.shape[i]=False;return x
 def begin(self,i):
  self.available();need(self.shape[i],'initialized slot required');self.loan=i
 def mutate(self,x):need(self.loan is not None and x is not None,'active loan/value required');self.values[self.loan]=x
 def end(self):need(self.loan is not None,'active loan required');self.loan=None
 def claim_current(self,frozen):
  self.available();need(frozen.instance==self.identity,'foreign binding')
  need(frozen.slots==tuple(self.values),'frozen observation is not current content')
 def destroy(self):
  self.available();self.values=[None]*len(self.values);self.shape=[False]*len(self.shape);self.live=False
 def check(self):assert self.shape==[v is not None for v in self.values]

scenarios=[]
def case(name,f):f();scenarios.append(name)
def saved_numeric():
 r=Region(1,2);r.write(0,4);r.write(1,9);old=r.freeze()
 f=ReadSavedNumber(old,1)
 r.begin(0);r.mutate(100);rejects(r.freeze);assert f.call(0)==5;r.end()
 assert r.freeze().slots==(100,9) and old.slots==(4,9)
 r.destroy();assert f.call(0)==5
case('function_captures_old_numeric_observation',saved_numeric)
def same_payload_family():
 r=Region(2,1);r.write(0,Const(3));snapshots=[r.freeze()]
 for _ in range(10):
  f=CallSavedFunction(snapshots[-1],0,1)
  r.begin(0);r.mutate(f);r.end();snapshots.append(r.freeze())
 assert [s.slots[0].call(0) for s in snapshots]==list(range(3,14))
 r.destroy();assert snapshots[-1].slots[0].call(99)==13
case('function_captures_earlier_same_family_without_a_cycle',same_payload_family)
def wrong_observation():
 a=Region(3,1);b=Region(4,1);a.write(0,7);b.write(0,7)
 rejects(lambda:a.claim_current(b.freeze()))
 old=a.freeze();a.begin(0);a.mutate(8);a.end()
 rejects(lambda:a.claim_current(old));a.claim_current(a.freeze())
case('foreign_or_stale_contents_do_not_certify_current_bytes',wrong_observation)
def base_only():
 r=Region(5,1,False);r.write(0,lambda:42);rejects(r.freeze);r.destroy()
 assert not r.live and r.shape==[False]
case('base_destruction_has_no_content_obligation',base_only)
def empty_capture():
 r=Region(6,0);assert r.freeze().slots==();r.destroy()
case('empty_sequence_needs_no_element_value',empty_capture)

# Positive histories: snapshots hold explicit immutable values. This exhaustive
# bounded exploration has no higher-order global lookup or hidden interpretation.
traces=transitions=0
for trace in product(('write0','write1','take','mut0','mut1','freeze','destroy'),repeat=3):
 r=Region(7,1);saved=[]
 for op in trace:
  try:
   if op.startswith('write'):r.write(0,int(op[-1]))
   elif op=='take':r.take(0)
   elif op.startswith('mut'):r.begin(0);r.mutate(int(op[-1]));r.end()
   elif op=='freeze':
    s=r.freeze();saved.append((s,s.slots))
   else:r.destroy()
  except Rejected:continue
  r.check();assert all(s.slots==old for s,old in saved);transitions+=1
 traces+=1

# Strict positivity, including aliases/associated projections/deferred carriers.
# A type under a function DOMAIN is forbidden recursively, even when a second
# contravariance would make ordinary variance positive. This is not a variance test.
aliases={
 'Alias':('seq','Self'),
 'foreign::AssociatedContents':('seq',('slot','Self')),
 'DeferredOfSelf':('seq',('slot',('snapshot','NativeSelf'))),
}
def expand(t,seen=frozenset()):
 if isinstance(t,str):
  if t in aliases:
   need(t not in seen,'unresolved alias cycle')
   return expand(aliases[t],seen|{t})
  return t
 if t==('snapshot','NativeSelf'):return 'Self'
 return (t[0],*(expand(x,seen) for x in t[1:]))
def contains_self(t):return t=='Self' or isinstance(t,tuple) and any(contains_self(x) for x in t[1:])
def validate_metadata(t):
 if isinstance(t,str):
  need(t in {'Self','Nat'},'missing type/positivity metadata');return
 need(isinstance(t,tuple) and len(t)>0,'malformed type')
 arity={'fn':2,'seq':1,'slot':1,'pair':2,'option':1,'snapshot':1}
 need(t[0] in arity,'missing constructor/associated-type/positivity metadata')
 need(len(t)==arity[t[0]]+1,'malformed constructor application')
 for arg in t[1:]:validate_metadata(arg)
def positive(t):
 t=expand(t)
 validate_metadata(t)
 if isinstance(t,str):return
 if t[0]=='fn':
  need(not contains_self(t[1]),'recursive occurrence under a function domain')
  positive(t[2]);return
 if t[0]=='unknown':raise Rejected('missing associated-type/positivity metadata')
 need(t[0] in {'seq','slot','pair','option','snapshot'},'unknown constructor')
 for arg in t[1:]:positive(arg)
types=[
 ('scalar','Nat',True),
 ('ordinary_function',('fn','Nat','Nat'),True),
 ('positive_recursive_sequence',('seq',('slot','Self')),True),
 ('positive_function_result',('fn','Nat','Self'),True),
 ('direct_negative',('fn','Self','Nat'),False),
 ('alias_negative',('fn','Alias','Nat'),False),
 ('associated_negative',('fn','foreign::AssociatedContents','Nat'),False),
 ('deferred_snapshot_negative',('fn','DeferredOfSelf','Nat'),False),
 ('double_negative_still_not_strictly_positive',('fn',('fn','Self','Nat'),'Nat'),False),
 ('missing_metadata',('unknown','Self'),False),
 ('missing_metadata_in_domain',('fn',('unknown','OpaqueFamily'),'Nat'),False),
 ('missing_metadata_in_nested_domain',('fn',('fn','Nat',('unknown','OpaqueFamily')),'Nat'),False),
 ('unknown_constructor_in_domain',('fn',('foreign_constructor','Nat'),'Nat'),False),
 ('unresolved_named_family_in_domain',('fn','foreign::UnknownFamily','Nat'),False),
]
positivity=[]
for name,t,expected in types:
 try:positive(t);result=True;reason=''
 except Rejected as e:result=False;reason=str(e)
 assert result==expected,(name,result)
 positivity.append(dict(name=name,accepted=result,reason=reason,type=t))

# Explicit operation dependencies. No source parser / alias inference is claimed.
terms=[('saved_data',frozenset(),False,True),('pending_data',frozenset({'loan'}),False,False),
       ('pending_inside_proof',frozenset({'loan'}),True,True)]
pending=[]
for name,deps,proof,expected in terms:
 result=proof or not deps;assert result==expected;pending.append(dict(name=name,accepted=result))
result=dict(scope=__doc__,scenarios=scenarios,histories=traces,successful_transitions=transitions,
            positivity_cases=positivity,pending_cases=pending)
(ROOT/'validation'/'model-results.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result))
