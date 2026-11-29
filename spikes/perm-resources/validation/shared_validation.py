#!/usr/bin/env python3
"""Claude's weaker shared-validation rule: finite evidence, not a kernel proof."""
from itertools import product
from pathlib import Path
import json
from algebra import EXCLUSIVE, SLOTS, FRACTION, REGIONS, AUTH, PAIR, Ledger

def validate_shared(ledger, p, q):
    # Preconditions: actual live holdings with stable descriptions, same instance.
    lp, a = ledger.live[p]
    lq, b = ledger.live[q]
    assert lp == lq
    assert ledger.invariant()
    conclusion = ledger.a.valid(ledger.a.join(a, b)) or a == b
    assert conclusion
    return conclusion

def exhaustive(algebra):
    counts = dict(valid_ledgers=0, calls=0, aliased_calls=0, distinct_calls=0,
                  equality_only=0, unequal_descriptions=0)
    for size in [1, 2, 3]:
        for pieces in product(algebra.values, repeat=size):
            total = algebra.empty
            for p in pieces: total = algebra.join(total, p)
            if not algebra.valid(total): continue
            counts['valid_ledgers'] += 1
            for i, j in product(range(size), repeat=2):
                a, b = pieces[i], pieces[j]
                compatible = algebra.valid(algebra.join(a, b))
                assert compatible or a == b, (algebra.name, pieces, i, j)
                counts['calls'] += 1
                counts['aliased_calls' if i == j else 'distinct_calls'] += 1
                if not compatible: counts['equality_only'] += 1
                if a != b:
                    assert compatible
                    counts['unequal_descriptions'] += 1
    return dict(algebra=algebra.name, **counts)

def run():
    rows = [exhaustive(a) for a in [EXCLUSIVE, SLOTS, FRACTION, REGIONS, AUTH, PAIR]]

    exclusive = Ledger(EXCLUSIVE)
    p = exclusive.create('open')
    assert validate_shared(exclusive, p, p)
    assert not EXCLUSIVE.valid(EXCLUSIVE.join('open', 'open'))

    arena = Ledger(SLOTS)
    root = arena.create((3, 3))
    root, handle = arena.split(root, (3, 0), (None, 3))
    assert validate_shared(arena, root, handle)
    a, b = arena.live[root][1], arena.live[handle][1]
    assert a != b and SLOTS.valid(SLOTS.join(a, b))
    index = 2
    assert index < a[0]

    # Equal descriptions are NOT evidence of aliasing: these are distinct tokens.
    shares = Ledger(FRACTION)
    whole = shares.create((4, 1))
    a, b = shares.split(whole, (2, 1), (2, 1))
    assert a != b and shares.live[a][1] == shares.live[b][1]
    assert validate_shared(shares, a, b) and validate_shared(shares, a, a)
    for row in [a, b]:
        assert shares.live[row][1][1] == 1

    # Both branches entail agreement whenever both descriptions are nonempty.
    agreement_cases = 0
    for a, b in product(FRACTION.values, repeat=2):
        if not FRACTION.valid(a) or not FRACTION.valid(b) or a[0] == 0 or b[0] == 0:
            continue
        if FRACTION.valid(FRACTION.join(a, b)) or a == b:
            assert a[1] == b[1]
            agreement_cases += 1

    # Descriptor equality cannot waive the SAME-INSTANCE precondition.
    foreign = shares.create((2, 1))
    live_tokens = list(shares.live)
    original = next(t for t in live_tokens if shares.live[t][0] != shares.live[foreign][0])
    try:
        validate_shared(shares, original, foreign)
    except AssertionError:
        pass
    else:
        raise AssertionError('wrong-instance call accepted')

    result = dict(exhaustive=rows, calls=sum(r['calls'] for r in rows),
                  nonempty_fraction_agreement_cases=agreement_cases,
                  focused_checks=['exclusive alias gives only equality',
                                  'arena different descriptions give bound',
                                  'distinct equal shares remain possible',
                                  'both disjuncts give fractional value agreement',
                                  'wrong instance rejected'])
    Path(__file__).with_name('shared-validation-results.json').write_text(json.dumps(result, indent=2)+'\n')
    print(f"shared validation: {result['calls']} calls across six finite algebras passed")
    print(f"fractional agreement: {agreement_cases} cases; five focused checks passed")

if __name__ == '__main__': run()
