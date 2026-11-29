# Review follow-up: shared validation and mutex invariants

November 29, 2026. These are corrections to the exploratory spike and a tested
candidate API, not owner adoption of new language semantics.

## Shared validation can return a weaker fact

Claude proposes the result:

```text
valid(join(held(a), held(b))) || held(a) === held(b)
```

Inputs are references to actual live tokens, with stable entry descriptions,
and a proof of the same resource instance. No separation evidence is needed.

The semantic argument is direct. If both references designate one holding,
their descriptions are the same. Otherwise they designate two distinct live
holdings. Commutativity and associativity let the global valid resource be
written as `join(join(held(a),held(b)),rest)`. Validity of parts gives the first
disjunct. This uses the existing global resource invariant and does not require
testing alias identity at runtime. It is a mathematical argument, not a kernel
mechanization in this spike.

`validation/shared_validation.py` exhaustively checks 9,140 calls on valid
ledgers of one to three holdings across the six finite resource algebras.
It includes aliased and distinct arguments, equal descriptions on distinct
tokens, arena bound recovery and wrong-instance rejection. Sixteen positive
fractional-agreement cases also pass. Finite checks are not an unbounded proof.

For the arena, `exactly(n)` has `Some(n)` as its exact count, while
`at_least(i+1)` has `None`. Their descriptions cannot be the same. Eliminating
that disjunct gives compatibility and then `i<n`. The Locus workload now
includes a candidate `lookup_bound` using shared references and an explicit
same-arena proof. The complete Locus implementation remains unchecked.

Keep strong owned/exclusive validation for unconditional compatibility. The
weaker shared rule does not establish which disjunct holds, does not count
holdings, and does not establish aliasing from description equality.

## Instance identity is a separate premise

The handle already stores identity indirectly in `lower: Perm<Slots>`. The
missing part was the API evidence connecting that instance to this arena.
Expose public observers for arena identity and handle-owner identity; `push`
exports their equality and preserves the arena identity. A lookup can require
that equality as an ordinary proof parameter. A brand is another encoding.
An unrelated handle does not become usable because its piece has the same type.
Runtime identity checking would require a runtime representation of identity;
an erased logical identity cannot itself drive a runtime conditional.

## Mutex correction

The proposed `AccountPair` has a `balance` proof field reading `left` and
`right`. `contracts.invariants.assignment` rejects the direct write used by
the Rust counterexample. Whole replacement proves a valid new value. Named
acquisition obeys the preservation and unwind rules already chosen in decision
125. `contracts.invariants.observed` guarantees validity when the value can be
observed, including after catch/recovery, subject to the existing trust boundary.

Therefore the earlier report overstated the gap for this type. No new poison
policy is needed to preserve its existing proof-field invariant. The Rust test
uses a plain tuple without that proof field; its failure motivates the rules
but is not a counterexample to them. Invariants relating protected data to state
outside that value remain the separate shared-invariant problem.

## Physical authorities do not require a separate token type

Generic `create` may use the same Resource description type as a physical
bridge while producing a fresh logical instance. That does not authorize use
of a physical handle bound to another instance. A bridge protects authoritative
pieces for its own instances and checks the pointer/handle correspondence.
The distinction is in instance identity, protected authority and contracts;
it need not be a second language-level resource category.

Those bridge contracts and their correspondence theorem still belong in the
permission-core RFC and its proposed trust inventory. No accepted trust entry
is added by this follow-up.
