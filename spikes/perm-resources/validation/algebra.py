#!/usr/bin/env python3
"""Finite resource models and adversarial witnesses. NOT kernel proofs.

The complete finite universes below are closed under join; fractions are
quarters, slot counts are bounded, and products/maps have fixed finite support.
The ledger is an executable oracle, not the proposed erased implementation.
"""
from dataclasses import dataclass
from itertools import product
import json
from pathlib import Path

BAD = ("invalid",)
REPORT = {"law_checks": [], "experiments": []}

@dataclass
class Algebra:
    name: str
    values: list
    empty: object
    join: object
    valid: object

def exclusive_join(a, b):
    if a == BAD or b == BAD: return BAD
    if a is None: return b
    if b is None: return a
    return BAD

EXCLUSIVE = Algebra("exclusive protocol state", [None, "closed", "open", BAD], None,
                    exclusive_join, lambda a: a != BAD)

def slots_join(a, b):
    if a == BAD or b == BAD: return BAD
    ae, al = a; be, bl = b
    if ae is not None and be is not None: return BAD
    return (ae if ae is not None else be, max(al, bl))

SLOTS = Algebra("canonical grow-only arena", [(e, l) for e in [None, 0, 1, 2, 3]
                for l in range(5)] + [BAD], (None, 0), slots_join,
                lambda a: a != BAD and (a[0] is None or a[1] <= a[0]))

def fraction_join(a, b):
    if a == BAD or b == BAD: return BAD
    aq, av = a; bq, bv = b
    if aq == 0: return b
    if bq == 0: return a
    if av != bv or aq + bq > 4: return BAD
    return (aq + bq, av)

FRACTION = Algebra("quarter shares with value agreement", [(0, None)] +
                   [(q, v) for q in range(1, 5) for v in [0, 1]] + [BAD],
                   (0, None), fraction_join, lambda a: a != BAD)

def regions_join(a, b):
    if a == BAD or b == BAD or a & b: return BAD
    return a | b

REGIONS = Algebra("three disjoint slots", list(range(8)) + [BAD], 0,
                  regions_join, lambda a: a != BAD)

# One optional authoritative state, plus fractions of a matching observation.
# Do NOT normalize invalid auth/fragment disagreement to BAD: compatibility
# can only become worse with composition; validity separately rejects it.
def auth_join(a, b):
    if a == BAD or b == BAD: return BAD
    aa, af = a; ba, bf = b
    if aa is not None and ba is not None: return BAD
    f = fraction_join(af, bf)
    if f == BAD: return BAD
    return (aa if aa is not None else ba, f)

AUTH = Algebra("authority plus agreeing fragments",
               [(a, f) for a in [None, 0, 1] for f in FRACTION.values if f != BAD] + [BAD],
               (None, FRACTION.empty), auth_join,
               lambda x: x != BAD and (x[0] is None or x[1][0] == 0 or x[0] == x[1][1]))

def pair_algebra(a, b, name):
    return Algebra(name, list(product(a.values, b.values)), (a.empty, b.empty),
                   lambda x, y: (a.join(x[0], y[0]), b.join(x[1], y[1])),
                   lambda x: a.valid(x[0]) and b.valid(x[1]))

PAIR = pair_algebra(EXCLUSIVE, EXCLUSIVE, "two-key finite ownership map")

def check_laws(a):
    counts = dict(valid_empty=1, unit=0, commutativity=0, associativity=0, valid_part=0, closure=0)
    assert a.valid(a.empty)
    for x in a.values:
        assert a.join(x, a.empty) == x, (a.name, "unit", x)
        counts["unit"] += 1
        for y in a.values:
            xy = a.join(x, y)
            assert xy in a.values, (a.name, "closure", xy)
            counts["closure"] += 1
            assert xy == a.join(y, x), (a.name, "commutativity", x, y)
            counts["commutativity"] += 1
            assert not a.valid(xy) or a.valid(x), (a.name, "valid_part", x, y)
            counts["valid_part"] += 1
            for z in a.values:
                assert a.join(xy, z) == a.join(x, a.join(y, z)), (a.name, "associativity", x, y, z)
                counts["associativity"] += 1
    REPORT["law_checks"].append({"algebra": a.name, "universe": len(a.values), **counts})

def updates(a, old, new):
    return all(not a.valid(a.join(old, f)) or a.valid(a.join(new, f)) for f in a.values)

class Ledger:
    """Actual holdings have distinct IDs. Descriptions and snapshots don't."""
    def __init__(self, algebra):
        self.a = algebra
        self.next_loc = self.next_token = 0
        self.live = {}
    def issue(self, loc, piece):
        t = self.next_token; self.next_token += 1
        self.live[t] = (loc, piece)
        return t
    def create(self, piece):
        assert self.a.valid(piece)
        loc = self.next_loc; self.next_loc += 1
        return self.issue(loc, piece)
    def total(self, loc):
        t = self.a.empty
        for l, p in self.live.values():
            if l == loc: t = self.a.join(t, p)
        return t
    def invariant(self):
        return all(self.a.valid(self.total(l)) for l, _ in self.live.values())
    def split(self, token, left, right):
        loc, old = self.live[token]
        assert old == self.a.join(left, right)
        del self.live[token]
        result = self.issue(loc, left), self.issue(loc, right)
        assert self.invariant()
        return result
    def validate(self, p, q):
        assert p != q, "two aliases are not two holdings"
        lp, a = self.live[p]; lq, b = self.live[q]
        assert lp == lq, "different instances"
        assert self.a.valid(self.a.join(a, b))
        return True
    def join(self, p, q):
        self.validate(p, q)
        loc, a = self.live.pop(p); _, b = self.live.pop(q)
        result = self.issue(loc, self.a.join(a, b))
        assert self.invariant()
        return result
    def update(self, token, new):
        loc, old = self.live[token]
        assert updates(self.a, old, new), "not frame preserving"
        del self.live[token]
        result = self.issue(loc, new)
        assert self.invariant()
        return result
    def discard(self, token):
        del self.live[token]
        assert self.invariant()

def rejects(f):
    try: f()
    except AssertionError: return
    raise AssertionError("expected rejection")

def experiment(name):
    def run(fn):
        fn()
        REPORT["experiments"].append({"name": name, "result": "pass"})
        return fn
    return run

def run():
    for a in [EXCLUSIVE, SLOTS, FRACTION, REGIONS, AUTH, PAIR]: check_laws(a)

    @experiment("original Slots join violates all-values commutativity")
    def original_slots():
        def join(a, b):
            ae, al, ac = a; be, bl, bc = b
            return (ae if ae is not None else be, max(al, bl), ac or bc or (ae is not None and be is not None))
        left, right = join((1,0,False),(2,0,False)), join((2,0,False),(1,0,False))
        assert left != right
        REPORT["original_slots_witness"] = {"left": left, "right": right}

    @experiment("read shares split and rejoin; half cannot change stored value")
    def fractions():
        l = Ledger(FRACTION); whole = l.create((4,0))
        a,b = l.split(whole,(2,0),(2,0)); l.validate(a,b)
        rejects(lambda: l.update(a,(2,1)))
        whole = l.join(a,b); whole = l.update(whole,(4,1))
        assert l.live[whole][1] == (4,1)

    @experiment("arena grows while handles retain valid lower bounds")
    def arena():
        l = Ledger(SLOTS); root = l.create((0,0)); handles=[]
        for n in range(1,4):
            root = l.update(root,(n,n))
            root,h = l.split(root,(n,0),(None,n)); handles.append(h)
            for h in handles: l.validate(root,h)
        h = handles.pop(); h1,h2 = l.split(h,(None,3),(None,3))
        l.validate(root,h1); l.validate(root,h2)
        rejects(lambda: l.update(root,(1,0)))

    @experiment("same-token validation rejected; its proposed conclusion is false")
    def alias():
        l=Ledger(EXCLUSIVE); p=l.create("open")
        assert not EXCLUSIVE.valid(EXCLUSIVE.join("open","open"))
        rejects(lambda:l.validate(p,p))

    @experiment("tokens from different arena instances cannot validate together")
    def wrong_instance():
        l=Ledger(SLOTS); a=l.create((1,0)); b=l.create((None,1))
        rejects(lambda:l.validate(a,b))

    @experiment("description snapshots cannot resurrect consumed holdings")
    def snapshots():
        l=Ledger(EXCLUSIVE); p=l.create("closed"); old=l.live[p]
        q=l.update(p,"open")
        assert old[1] == "closed" and l.live[q][1] == "open"
        assert p not in l.live

    @experiment("generic update of exclusive protocol state can fabricate Open")
    def fake_open():
        assert updates(EXCLUSIVE,"closed","open")
        l=Ledger(EXCLUSIVE); p=l.create("closed"); l.update(p,"open")
        # No file syscall occurred. Logical consistency is not machine correspondence.

    @experiment("machine authority blocks ghost fragment changes")
    def authority():
        l=Ledger(AUTH)
        total=l.create((0,(4,0)))
        machine,user=l.split(total,(0,(0,None)),(None,(4,0)))
        rejects(lambda:l.update(user,(None,(4,1))))
        # A designated real-world primitive has BOTH sides for a joint transition.
        total=l.join(machine,user); total=l.update(total,(1,(4,1)))
        machine,user=l.split(total,(1,(0,None)),(None,(4,1)))
        l.validate(machine,user)

    @experiment("aggregate ownership can extract and return a component")
    def aggregate():
        l=Ledger(PAIR); p=l.create(("open","closed"))
        a,b=l.split(p,("open",None),(None,"closed"))
        a=l.update(a,("closed",None)); p=l.join(a,b)
        assert l.live[p][1] == ("closed","closed")

    @experiment("disjoint regions split; overlap is invalid")
    def regions():
        l=Ledger(REGIONS); p=l.create(7); a,b=l.split(p,3,4)
        l.validate(a,b); l.join(a,b)
        assert not REGIONS.valid(REGIONS.join(3,2))

    @experiment("discarding authority preserves validity but does not close a file")
    def affine():
        l=Ledger(EXCLUSIVE); p=l.create("open"); l.discard(p)
        assert not l.live

    @experiment("fresh ghost identity differs even when machine addresses coincide")
    def identities():
        l=Ledger(EXCLUSIVE); a=l.create("open"); b=l.create("open")
        assert l.live[a][0] != l.live[b][0]

    out=Path(__file__).with_name("algebra-results.json")
    out.write_text(json.dumps(REPORT,indent=2)+"\n")
    print(f"resource algebras: {len(REPORT['law_checks'])} passed; adversarial/protocol experiments: {len(REPORT['experiments'])} passed")
    print(f"finite law assertions: {sum(sum(v for k,v in row.items() if k not in ('algebra','universe')) for row in REPORT['law_checks'])}")

if __name__ == "__main__": run()
