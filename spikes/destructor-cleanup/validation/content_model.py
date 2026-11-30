#!/usr/bin/env python3
"""Executable diagnostic model of shape/content correspondence, NOT a kernel proof.
The history table, authority and runtime values are test state, not the proposed
runtime representation. Pending-dependency tests use hand-authored term IR.
"""
from dataclasses import dataclass
from itertools import product
from pathlib import Path
import copy
import json

ROOT = Path(__file__).resolve().parents[1]

class Rejected(Exception):
    pass

def require(condition, reason):
    if not condition:
        raise Rejected(reason)

@dataclass(frozen=True)
class Type:
    name: str
    stable: bool
    inhabits: object
    snapshot: object = lambda x: x

U32 = Type('u32', True, lambda x: type(x) is int and 0 <= x < 2**32)
BOOL = Type('bool', True, lambda x: type(x) is bool)
VOID = Type('empty', True, lambda x: False)
CLOSURE = Type('closure', False, lambda x: callable(x))
EXTERNAL = Type('external', False, lambda x: isinstance(x, list))

@dataclass
class Allocation:
    identity: int
    address: int
    ty: Type
    values: list
    authority: list  # Uninit=None, Init(version)=integer; private bridge state
    live: bool = True
    loan: object = None

@dataclass
class Token:
    instance: int
    slots: dict  # client description; no T snapshot in this base shape

@dataclass
class Loan:
    allocation: Allocation
    token: Token
    index: int
    child_live: bool = False
    live: bool = True

class Bridge:
    def __init__(self):
        self.next_instance = 0
        self.next_version = 0
        self.history = {}  # append-only historical snapshots, keyed by type/version
        self.issued = {}   # once-only type association
        self.events = []

    def allocate(self, ty, capacity, address=4096):
        identity = self.next_instance
        self.next_instance += 1
        a = Allocation(identity, address, ty, [None]*capacity, [None]*capacity)
        return a, Token(identity, dict(enumerate(a.authority)))

    def matching(self, a, p):
        require(a.live, 'retired allocation')
        require(a.identity == p.instance, 'foreign instance')
        require(a.loan is None, 'parent permission suspended by mutable loan')
        require(all(a.authority[i] == v for i, v in p.slots.items()), 'client disagrees with protected authority')

    def whole(self, a, p):
        self.matching(a, p)
        require(set(p.slots) == set(range(len(a.authority))), 'whole authority required')

    def record(self, a, value):
        require(a.ty.inhabits(value), 'not a valid value of the allocated type')
        v = self.next_version
        self.next_version += 1
        self.issued[v] = a.ty.name
        if a.ty.stable:
            self.history[(a.ty.name, v)] = copy.deepcopy(a.ty.snapshot(value))
        return v

    def stored(self, ty, version):
        require(ty.stable, 'persistent contents require StableSnapshot')
        # An explicit Option encoding, so Some(None) would differ from None.
        # Unknown is META-LEVEL lack of a known equation, not a Maybe constructor.
        # A total pure stored function cannot change None to Some later.
        if version not in self.issued:
            return ('Unknown',)
        key = (ty.name, version)
        return ('Some', copy.deepcopy(self.history[key])) if key in self.history else ('None',)

    def write(self, a, p, i, value):
        self.matching(a, p)
        require(i in p.slots and p.slots[i] is None, 'exclusive uninitialized slot required')
        v = self.record(a, value)
        a.values[i] = value
        a.authority[i] = p.slots[i] = v
        self.events.append(('write', a.identity, i, v))
        return v

    def borrow(self, a, p, i):
        self.matching(a, p)
        require(i in p.slots and p.slots[i] is not None, 'initialized readable slot required')
        return a.values[i]  # diagnostic immutable-value cases only; no reference model

    def take(self, a, p, i):
        value = self.borrow(a, p, i)
        a.values[i] = None
        a.authority[i] = p.slots[i] = None
        return value

    def begin_mut(self, a, p, i):
        self.borrow(a, p, i)
        loan = Loan(a, p, i)
        a.loan = loan
        # No future version is returned, recorded, or exposed as ordinary data.
        return loan

    def mutate(self, loan, value, through_child=False):
        require(loan.live, 'ended loan')
        require(loan.child_live == through_child, 'wrong active reborrow')
        require(loan.allocation.ty.inhabits(value), 'invalid assigned value')
        loan.allocation.values[loan.index] = value

    def reborrow(self, loan):
        require(loan.live and not loan.child_live, 'loan not available')
        loan.child_live = True

    def end_child(self, loan):
        require(loan.live and loan.child_live, 'no child loan')
        loan.child_live = False

    def end_mut(self, loan):
        require(loan.live and not loan.child_live, 'original loan still has a reborrow')
        a, p, i = loan.allocation, loan.token, loan.index
        # Logical loan-completion transition; not a runtime guard or callback.
        v = self.record(a, a.values[i])
        a.authority[i] = p.slots[i] = v
        a.loan = None
        loan.live = False
        self.events.append(('end_loan', a.identity, i, v))
        return v

    def generic_update(self, a, p, replacement):
        self.matching(a, p)
        # A diagnostic check against the actual protected frame. A real Resource
        # update must preserve EVERY valid frame, not only this observed one.
        require(set(replacement) <= set(p.slots), 'cannot invent client authority')
        require(all(a.authority[i] == v for i,v in replacement.items()), 'protected frame forbids invented physical transition')
        p.slots = dict(replacement)

    def free(self, a, p):
        self.whole(a, p)
        require(all(v is None for v in a.authority), 'cannot free initialized slots')
        a.live = False
        p.slots = {}
        self.events.append(('free', a.identity))

    def destroy(self, a, p):
        self.whole(a, p)
        # Successful destructor completion only. Prior spike separately tests
        # real unwind/drop behavior; this model does not pretend to re-prove it.
        for i,v in enumerate(a.authority):
            if v is not None:
                self.take(a, p, i)
                self.events.append(('drop', a.identity, i))
        self.free(a, p)

    def elements(self, a, p, length):
        self.whole(a, p)
        require(a.ty.stable, 'no content observer for this type')
        require(0 <= length <= len(a.authority), 'bounds')
        require(all(v is not None for v in a.authority[:length]), 'prefix initialized')
        require(all(v is None for v in a.authority[length:]), 'rest uninitialized')
        values = [self.stored(a.ty,v) for v in a.authority[:length]]
        require(all(s[0] == 'Some' for s in values), 'needs content-readiness certificate')
        return [s[1] for s in values]

checks=[]
def case(name, f):
    f()
    checks.append(name)

def rejects(f):
    try: f()
    except Rejected: return
    raise AssertionError('expected rejection')

def empty_and_wrong_type():
    b=Bridge();a,p=b.allocate(U32,1);v=b.write(a,p,0,7)
    assert b.stored(U32,v)==('Some',7)
    assert b.stored(VOID,v)==('None',)
    assert b.stored(BOOL,v)==('None',)
    assert b.stored(U32,999)==('Unknown',) # no None promise for a future ID
    empty,ep=b.allocate(VOID,0);b.destroy(empty,ep)
    rejects(lambda:b.write(*b.allocate(VOID,1),0,7))
case('empty_wrong_type_none_and_unissued_stamp_unknown',empty_and_wrong_type)

def native_only():
    b=Bridge();a,p=b.allocate(CLOSURE,1);v=b.write(a,p,0,lambda:7)
    rejects(lambda:b.stored(CLOSURE,v))
    assert b.borrow(a,p,0)()==7
    b.destroy(a,p);assert not a.live
case('closure_base_destruction_without_snapshot',native_only)

def stability():
    b=Bridge();a,p=b.allocate(EXTERNAL,1);v=b.write(a,p,0,[1])
    b.borrow(a,p,0)[0]=2  # external state changes without a write/loan event
    assert b.borrow(a,p,0)==[2]
    rejects(lambda:b.stored(EXTERNAL,v))
    b.destroy(a,p)
case('unstable_external_contents_have_no_persistent_equation',stability)

def stable_frame():
    b=Bridge();a,p=b.allocate(U32,2);v0=b.write(a,p,0,3);v1=b.write(a,p,1,9)
    assert b.elements(a,p,2)==[3,9]
    loan=b.begin_mut(a,p,0)
    rejects(lambda:b.borrow(a,p,1)) # first interface borrows the whole Perm
    rejects(lambda:b.free(a,p))
    assert b.stored(U32,v0)==('Some',3) # historical, not a claim about live bytes
    b.reborrow(loan)
    rejects(lambda:b.end_mut(loan))
    rejects(lambda:b.mutate(loan,5))
    b.mutate(loan,6,through_child=True);b.end_child(loan)
    v2=b.end_mut(loan)
    assert v2!=v0 and a.authority[1]==v1
    assert b.elements(a,p,2)==[6,9]
    assert b.stored(U32,v0)==('Some',3)
    rejects(lambda:b.mutate(loan,10))
case('loan_escrow_reborrows_and_unrelated_stamp_framing',stable_frame)

def protected():
    b=Bridge();a,p=b.allocate(U32,1);v=b.write(a,p,0,3)
    other,q=b.allocate(U32,1);seven=b.write(other,q,0,7)
    rejects(lambda:b.generic_update(a,p,{0:seven}))
    rejects(lambda:b.generic_update(a,p,{0:None}))
    rejects(lambda:b.free(a,p))
    rejects(lambda:b.take(a,q,0))
    assert b.borrow(a,p,0)==3 and p.slots[0]==v
    b.generic_update(a,p,{}) # affine abandonment is allowed
    assert a.live and a.values==[3]
    rejects(lambda:b.free(a,p))
case('generic_updates_cannot_forge_writes_or_free_after_abandonment',protected)

def reuse():
    b=Bridge();a,p=b.allocate(U32,1,address=4096);v=b.write(a,p,0,3)
    old_id=a.identity;old_token=copy.deepcopy(p)
    b.destroy(a,p)
    new,np=b.allocate(U32,1,address=4096);v2=b.write(new,np,0,4)
    assert new.address==a.address and new.identity!=old_id and v!=v2
    assert b.stored(U32,v)==('Some',3)
    rejects(lambda:b.take(new,old_token,0))
case('address_reuse_preserves_history_without_resurrecting_authority',reuse)

# Adversarial controls exhibit contradictions/lost correspondence when checks
# are removed. They are not run through the corrected bridge as accepted cases.
negative=[]
records={0:3};saved=records[0];records[0]=7
assert saved!=records[0];negative.append('reused_stamp_changes_a_historical_fact')
physical=3;client_stamp=1;records={0:3,1:7}
assert physical!=records[client_stamp];negative.append('unprotected_stamp_update_lies_about_memory')
assert all(n!=n+1 for n in range(256))
negative.append('early_future_nat_then_assign_plus_one_has_no_fixed_point_in_checked_range')
# A SECOND, stronger counterexample needs no early future version: a payload's
# logical function is diagonal over all versions. This Python runtime mirror is
# deliberately impure (it consults the audit table), so RecursionError alone is
# not a theorem. The corresponding immutable logical equations are the actual
# reason the proposed generic interface is inconsistent; see higher_order_diagonal.lc.
bad_bridge=Bridge()
FUNCTION=Type('function_payload',True,callable)
a,p=bad_bridge.allocate(FUNCTION,1)
def diagonal(v):
    observation=bad_bridge.stored(FUNCTION,v)
    if observation[0]=='Some':
        return observation[1](v)+1
    return 0
v=bad_bridge.write(a,p,0,diagonal)
try:
    diagonal(v)
except RecursionError:
    negative.append('generic_function_recording_breaks_totality_in_runtime_mirror')
else:
    raise AssertionError('the deliberately bad generic interpretation hid the diagonal')
# Symbolic equations after writing Payload{f:diagonal}: d(v)=f(v)+1=d(v)+1.
# A real Locus elaborator/kernel must check the construction, rewriting and Nat
# contradiction. Neither this runtime mirror nor the finite test supplies that proof.

# The general n != n+1 statement requires arithmetic proof; finite check alone
# is not that theorem. The Locus candidate displays the symbolic contradiction.

# Bounded exploration reuses the SAME transition implementation for content and
# base operations; checks invariants after each successful operation.
explored=0;transitions=0
operations=('write0','write1','take0','mut0','mut1','observe','destroy')
for trace in product(operations,repeat=4):
    b=Bridge();a,p=b.allocate(U32,1)
    for op in trace:
        old_history=copy.deepcopy(b.history)
        try:
            if op.startswith('write'):b.write(a,p,0,int(op[-1]))
            elif op=='take0':b.take(a,p,0)
            elif op.startswith('mut'):
                loan=b.begin_mut(a,p,0);b.mutate(loan,int(op[-1]));b.end_mut(loan)
            elif op=='observe':b.elements(a,p,0 if a.authority[0] is None else 1)
            else:b.destroy(a,p)
        except Rejected:
            continue
        transitions+=1
        assert all(b.history[k]==v for k,v in old_history.items())
        if a.live:
            assert p.slots==dict(enumerate(a.authority))
            if a.authority[0] is not None:
                assert b.stored(U32,a.authority[0])==('Some',a.values[0])
    explored+=1

# Explicit dependency-bearing term IR: no frontend/name-resolution claim.
@dataclass(frozen=True)
class Term:
    pending: frozenset = frozenset()

def apply(*args): return Term(frozenset().union(*(x.pending for x in args)))
def use(term, proof=False, ended=frozenset()):
    require(proof or term.pending<=ended, 'pending final content used as data')
future=Term(frozenset({'loan0'}));old=Term()
ir_cases=[]
for name,term,proof,ended,accepted in [
    ('future_stamp_as_data',future,False,frozenset(),False),
    ('stored_of_future_stamp_as_data',apply(future),False,frozenset(),False),
    ('aliased_future_then_logic_call',apply(apply(future)),False,frozenset(),False),
    ('future_inside_returned_proof',apply(future),True,frozenset(),True),
    ('completed_current_stamp',future,False,frozenset({'loan0'}),True),
    ('historical_content_during_loan',old,False,frozenset(),True),
]:
    try:use(term,proof,ended);actual=True
    except Rejected:actual=False
    assert actual==accepted
    ir_cases.append(dict(name=name,accepted=actual))

result=dict(scope=__doc__,scenarios=checks,negative_controls=negative,
            explored_traces=explored,successful_transitions=transitions,pending_term_ir=ir_cases)
(ROOT/'validation'/'content-model-results.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result))
