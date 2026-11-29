# Borrowed lookup and canonical equality policies

**Owner-approved design record, 28 November 2026.** This records the I08b
direction after the [meta-results and refinement design](meta-results-and-refinement.md).
RFC/specification reconciliation and Locus implementation are still pending.
The signatures below are design source, not compiled library code. This note
adds no trusted fact, snapshot override, runtime blanket implementation or
special compiler treatment for hashing.

The architecture replaces `BorrowSpec`, `borrow_verified` and `ProvideBorrow`
with one refinement of the actual Rust `Borrow` method and separate compatibility
laws. A certificate identifies the exact selected native implementation,
including its trait arguments and generic conditions. Existing implementations
and newly written implementations use the same evidence interface. A public
Rust marker is not checked evidence.

**Later capture decision, 28 November 2026:** the owner selected
[model-default capture and model-aligned comparison](model-capture.md).
The snapshot-domain EqOf direction below is retained as the earlier design
record, not the current target for aligned standard-shaped collections.
Their policies now use the key model's Equiv; Borrow's primitive projection
remains on snapshots. The [migration issue](../issues/model-capture-and-trait-observations.md)
tracks the complete signature, law and example reconciliation.

## Equality and EqOf

For homogeneous comparison, the designated Locus `PartialEq` refinement exposes
one logical relation over snapshots. Its symmetry and transitivity laws hold
for every snapshot, including hypothetical snapshots that are not valid captures.
`Eq` adds reflexivity of that same relation. Neither law is assumed merely from
Rust's marker traits. Runtime contracts establish correspondence on actual
values after normal return; they promise neither termination nor panic freedom.

```locus
pub trait PartialEq: Snapshot refines std::cmp::PartialEq<Self> {
    logic fn equiv(a: Snap<Self>, b: Snap<Self>) -> Prop;

    logic fn symm(a: Snap<Self>, b: Snap<Self>, ab: @Self::equiv(a, b))
        -> @Self::equiv(b, a);
    logic fn trans(a: Snap<Self>, b: Snap<Self>, c: Snap<Self>,
                   ab: @Self::equiv(a, b), bc: @Self::equiv(b, c))
        -> @Self::equiv(a, c);

    fn eq(&self, other: &Self) -> (r: bool) # {
        agrees: @iff(r, Self::equiv(snap(self), snap(other))),
    };
    fn ne(&self, other: &Self) -> (r: bool) # {
        agrees: @iff(r, !Self::equiv(snap(self), snap(other))),
    };
}

pub trait Eq: PartialEq refines std::cmp::Eq {
    logic fn refl(a: Snap<Self>) -> @Self::equiv(a, a);
}
```

The `ne` guarantee must be established for the actual inherited default or
override; an overridden method does not inherit a proof about another body.
This sketch covers `PartialEq<Self>`. Heterogeneous `PartialEq<Rhs>` and its
cross-type laws remain separate API reconciliation work.

`EqOf<T>` is an ordinary logical library policy. For `T` with the designated
comparison certificate, its `PartialEquiv<Snap<T>>::equiv(a,b)` is exactly
`<T as locus::cmp::PartialEq>::equiv(a,b)`, and its symmetry/transitivity lemmas
delegate to that evidence. With `T: locus::cmp::Eq`, it also implements
`Equiv<Snap<T>>` using the same relation and the reflexivity proof. This is not
an associated relation type that every author must declare. The policy's
marker representation still needs the ordinary logical-type lowering checks.

`EqOf<T>` is tied to the designated static comparison view. A stronger custom
certificate or monomorphization cannot silently replace the relation. It does
not install `PartialEquiv` on `Snap<T>` or change that type's global logical
`==`. `===` remains non-overridable sameness. Diagnostics qualify `equiv` by
its trait path rather than introducing another name for the same concept.

IEEE equality, once a sufficient float snapshot and operation model exist,
can supply symmetry and transitivity without reflexivity at NaNs. It therefore
fits `PartialEquiv`, not `Equiv`, without making NaNs reflexively equal in the
runtime bridge. This record does not implement float support.

## Optional lawful-extension helper

An author may define a relation already lawful on all snapshots, or use an
ordinary pure, erased library function:

```locus
logic fn extend_equiv<A: Logical>(
    domain: logic fn(A) -> Prop,
    relation: logic fn(A, A) -> Prop,
    a: A,
    b: A,
) -> Prop {
    if domain(a) && domain(b) { relation(a, b) } else { a === b }
}
```

Here `relation` is total as a logical function, but its symmetry/transitivity
need only be proved on `domain`. The library must prove agreement on that
domain, global symmetry and transitivity, and global reflexivity when the
restricted relation is reflexive. The same extension supports partial
equivalence: it does not manufacture reflexivity for valid inputs on which
`relation` is non-reflexive. Calling the helper is not evidence of its laws;
the author's restricted proofs and the checked library lemmas supply them.

For transitivity, a mixed-domain related pair can only use sameness, which
transports domain membership. Thus a chain either lies in the domain, where
the supplied transitivity proof applies, or reduces to sameness. No axiom,
macro, runtime test or intrinsic is needed. Actual kernel-checked lemma bodies
remain library implementation work.

The default predicate is the existing compiler-supplied `T::valid(s)` from
`models.valid`; a legal capture establishes it (`models.valid.captured`). It is
necessary structural validity, not a proof of live allocation existence or
every private representation invariant. If a stronger predicate is used, actual
input membership must be established separately. The borrowing laws below
still quantify under their stated `T::valid` premises, not that stronger
predicate. The extension does not automatically discharge those laws.

Snapshot adequacy remains a precondition for the runtime correspondence proof.
For example, a lawful Rust comparison reading `Opaque<u32>` payloads cannot be
specified by a relation on the wrapper's `Unit` snapshots. The helper extends
an expressible relation; it cannot recover erased observations. Any maintained
logical observation requires its own verified correspondence to runtime state.

### Branch evidence for proof-taking relations

The existing rule `proofs.facts.named`, introduced by RFC 0003, specifies
`if h: P { ... } else { ... }` in logical code: `h` proves `P` in the true
branch and `!P` in the false branch. Thus a helper variant whose relation needs
validity proofs can use the explicit binder:

```locus
// Body sketch: checked_relation takes a, b, @domain(a), @domain(b).
if both: domain(a) && domain(b) {
    let pa: @domain(a) = linear((both,));
    let pb: @domain(b) = linear((both,));
    checked_relation(a, b, pa, pb)
} else {
    a === b
}
```

No claim about an unnamed condition supplying named proofs is required. The
general dependent higher-order parameter encoding still needs checking when
the variant is implemented; the branch-evidence rule itself is already written.
No new branch syntax or proof-search behavior is adopted here.

## Borrow refinement

```locus
pub trait Borrow<Q: Snapshot + ?Sized>: Snapshot
    refines std::borrow::Borrow<Q>
{
    logic fn borrowed(s: Snap<Self>) -> Snap<Q>;

    logic fn borrowed_valid(s: Snap<Self>, valid: @Self::valid(s))
        -> @Q::valid(Self::borrowed(s));

    fn borrow<'a>(&'a self) -> (q: &'a Q) # {
        projection: @(snap(q) === Self::borrowed(snap(self))),
    };
}
```

The returned reference has Rust's lifetime and the existing snapshot framing;
the equation adds no pointer identity or permission claim. The projection may
forget fields. Its validity law is needed when logical reasoning applies query
laws to projected snapshots without executing `borrow`.

A refinement may add logical evidence requirements to trait parameters, as
`Q: Snapshot` does here, when the erased requirements remain those of the base
trait. This extends the conditional-evidence rule to trait-parameter bounds.
Missing snapshot evidence removes certification, not the ordinary Rust
`Borrow<Q: ?Sized>` implementation. Runtime bounds, associated runtime items,
call resolution and Rust coherence cannot change through this rule.

## Independent compatibility laws

`EK` and `EQ` are policies, not heterogeneous operand types. The default
policies come from the designated comparisons. Explicit policy arguments remain
possible; they require their own compatibility evidence and do not redirect
any runtime method. In the signatures below, `Hash::trace` and `Ord::compare`
denote the logical members of their proposed native refinements; the complete
hashing and ordering API inventories still need reconciliation.

```locus
pub trait BorrowEquiv<Q, EK = EqOf<Self>, EQ = EqOf<Q>>: Borrow<Q>
where
    Q: Snapshot + ?Sized,
    EK: Equiv<Snap<Self>>,
    EQ: Equiv<Snap<Q>>,
{
    logic fn equivalence_agrees(a: Snap<Self>, b: Snap<Self>,
                               va: @Self::valid(a), vb: @Self::valid(b))
        -> @iff(EK::equiv(a, b),
                EQ::equiv(Self::borrowed(a), Self::borrowed(b)));
}

pub trait BorrowHash<Q>: Borrow<Q> + Hash
where Q: Snapshot + Hash + ?Sized {
    logic fn hash_agrees(a: Snap<Self>, valid: @Self::valid(a))
        -> @(Self::trace(a) === Q::trace(Self::borrowed(a)));
}

pub trait BorrowOrd<Q>: Borrow<Q> + Ord
where Q: Snapshot + Ord + ?Sized {
    logic fn order_agrees(a: Snap<Self>, b: Snap<Self>,
                         va: @Self::valid(a), vb: @Self::valid(b))
        -> @(Self::compare(a, b) ===
             Q::compare(Self::borrowed(a), Self::borrowed(b)));
}
```

For ordinary runtime map lookup, `EK = EqOf<K>` and `EQ = EqOf<Q>`; the query
argument determines `Q`. No free equality-policy parameter needs inference at
the lookup call. Using these defaults requires the corresponding equality
certificates. A different explicit policy does not implicitly certify the
native comparison against that policy.

| Use | Borrow-related evidence |
|---|---|
| Specified borrowed observation | `Borrow<Q>` |
| Hash-map lookup | `BorrowEquiv<Q>` and `BorrowHash<Q>` |
| Tree-map lookup | `BorrowOrd<Q>` |

Both collection families also require their ordinary certified comparison laws.
Hash lookup needs lawful equivalence and `EquivHash` for the selected policies,
plus compatible table hasher/builder states. `BorrowHash` alone proves no
equality law. For any valid query `q`, matching means
`EqOf<Q>::equiv(borrowed(k), q)`, whether or not `q` is in the projection's image.
Reflection in `BorrowEquiv` ensures two matching keys belong to one key class.

For trees, both ordering certificates must tie `Equal` to the selected policies.
Then the full comparison equation derives borrowed equivalence by a library
lemma: key equivalence iff key comparison is `Equal`, iff query comparison is
`Equal`, iff projected query equivalence. Do not require an additional
independently supplied `BorrowEquiv` implementation. Preserving only `Equal`
without the full comparison would still allow a reversed search direction.

## Collection policy and stability

Standard-shaped runtime collections that call the key's ordinary comparison
use `EqOf<K>` as their canonical policy. Logical `Map<K,V,E>` and `Set<K,E>`
retain explicit policies and their existing default `Same`. Collections taking
an explicit comparator can use the policy that comparator certifies.

Agreement on actual values need not be global policy equality. On
`Snap<u8> = Nat`, sameness and equality modulo 256 agree for valid byte captures
but differ on hypothetical 0 and 256. Conversion between logical policies needs
the appropriate explicit theorem; the runtime bridge does not justify a global
rewrite of those policies.

The owner-approved [StableSnapshot property](stable-snapshots.md) supplies the
initial shared-access stability requirement for stored keys, borrowed query
types and builders on certified operations that need it. The property follows
the capture recipe, including barriers and cuts; a changing erased cache need
not disqualify a key. Equality/hash/order laws and the extension helper do not
establish it. Collections separately owe encapsulation, observation-preserving
moves and restructuring, wrapper correspondence and unwind validity. The
runtime container declarations retain their ordinary Rust bounds.

The [capture-domain reconciliation](../issues/model-capture-and-trait-observations.md)
tracks the owner's later model-default direction. The snapshot-domain policies
in this note do not silently become model-domain policies; that requires
stating the relation between those observations.

## Certificate inventory and first test

The first acceptance test is a generic certificate on core's existing
`Borrow<T> for T`, including `T: Snapshot + ?Sized`. Its projection is identity,
its validity lemma returns the supplied proof, and its runtime equation must
be established for that exact existing implementation. Default-policy
equivalence, hash and order compatibility reduce to the same observations and
operations. There is no second Rust blanket implementation: generating one
would conflict with core.

The test must exercise a downstream generic caller and unsized queries such as
`str`; ordinary Rust callers must continue working without Locus evidence.
Reject forged registration and a correct independent helper attached to a wrong
native implementation. The earlier Rust spike exercises identity borrowing but
does not implement this certificate mechanism or prove the Locus contract.

Further inventory: `String -> str`; `&T`, `&mut T`, `Box<T>`, `Rc<T>` and `Arc<T>`
to `T`; `Vec<T> -> [T]`; and `Cow<'a,B> -> B`. Certify the exact selected generic
implementation, with its real bounds and overrides. Snapshot support, shared
state, allocator bounds and `Cow`'s owned branch are prerequisites where relevant.
Vector/slice hash compatibility also needs the native batch-hashing contracts;
sample element hashes are insufficient. These are planned certificates, not
newly trusted declarations or claims of available snapshot support.

The [implementation and reconciliation issue](../issues/borrowed-lookup-certificates.md)
tracks the first test, optional helper lemmas, equality and policy lowering,
library certificates, key stability and RFC/specification migration. The
independent I04 choice between exact emission and state-effect contracts is
not decided by this note; equal logical traces remain the stated compatibility
condition under either checked bridge.
