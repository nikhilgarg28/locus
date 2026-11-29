# RFC 0009: Permissions and resources

- **Status:** proposed
- **Issue:** [permission-resource-algebra](../../issues/permission-resource-algebra.md), [permissioned-pointers](../../issues/permissioned-pointers.md)
- **Supersedes:** none

## Summary

Use private, non-`Copy`, zero-sized runtime tokens `Perm<R>` to own pieces of a
resource. Their descriptions are ordinary logical data; their authority is not.
Rust checks moves and borrows. A library `Resource` describes composition and
permitted state changes. Shared validation returns compatibility **or sameness
of descriptions**, so passing the same token twice never doubles its authority.

The owner adopted this baseline and the shared-validation rule on 2026-11-29.
This RFC specifies that core and proposes the next memory and file interfaces.
It does **not** settle general multi-loan restoration, dismantling `Drop` owners,
or external lock invariants. Those have explicit decision issues and open tests.
No Locus compiler or kernel has checked the spike's programs.

**Dependencies and scope.** This draft uses the model/snapshot decisions in
[model-capture](../model-capture.md) and the meta-result channel of
[meta-results-and-refinement](../meta-results-and-refinement.md), whose full
spec reconciliation is separate. Precise resource contracts use `snap!`, never
implicit model capture. It does not reopen capture, add meta inputs, or add a
linear logical sort. The proposed trust delta below must be accepted and entered
in `design/TRUST.md` before implementing the primitives; this PR does not activate
new trust. Concurrency proofs remain beyond the initial core, consistent with
the vision's current scope.

## Motivation

An arena's root records its exact length; a handle records a lower bound. Reading
both should establish that the handle is in range without mutably borrowing
either. An aliased exclusive permission must not establish a contradiction.

```rust
// Library declarations and complete client examples are in spec/resources.md
// and litmus/resources. Here `root` and `handle` are actual live tokens.
validate_shared(root, handle, same_instance);
// Now: valid(join(held(root), held(handle))) || held(root) === held(handle).
// exact(n) and lower(i+1) have different constructors: eliminate the second
// branch, then the resource's own lemma establishes i < n.
```

The same core should express disjoint initialized memory, agreement between
fractional readers, a grow-only arena, and ownership of an open file handle.
It must not turn a logical `Closed -> Open` update into a real system call.

The [resource spike](../../spikes/perm-resources/REPORT.md) tests Rust encodings,
real memory/file wrappers and finite algebras. Its
[review follow-up](../../spikes/perm-resources/REVIEW_FOLLOWUP.md) tests the weaker
shared rule. Those are evidence for a design, not an implementation dependency.

## Design

### 1. Two kinds of thing, using existing kinds of value

`R: Resource` is a logical description. It can be copied, saved in a snapshot,
quantified over and returned as meta data. `Perm<R>` is a runtime token with
private logical fields `instance: Loc` and `piece: R`. Its runtime size is zero;
it has no `Copy`, `Clone`, `Default`, public constructor, or runtime destructor.
Moving it transfers authority; dropping or forgetting it can forfeit authority.
It cannot be put in a meta result: the ordinary result carries the token and
the meta result carries proofs about it. No ghost branch may decide which live
token is consumed or which runtime operation executes.

Free logic observers `location(Snap<Perm<R>>) -> Loc` and
`held(Snap<Perm<R>>) -> R` expose descriptions. They neither produce a token nor
observe memory. `Loc` is an opaque logical instance identity, not a pointer
address. Even distinct live ZSTs may have the same runtime address. Snapshot
sameness of tokens implies neither aliasing nor permission interchangeability.

`Perm<R>` has private fields, but its logical type argument means it is **not
automatically a sealed type at the Rust boundary** under
`logic.boundary.logical-data`. A concrete runtime wrapper holding it privately
can be sealed under the existing rules. Nothing here makes `black_box::<Perm<R>>`
or direct exported proof-dependent APIs legal. Existing library exceptions,
sealed wrappers, and ordinary proof-input restrictions still apply.

### 2. Resource laws and live holdings

`Resource` is an ordinary logical trait with:

```rust
pub trait Resource: Logical {
    logic fn empty() -> Self;
    logic fn join(a: Self, b: Self) -> Self;
    logic fn valid(a: Self) -> Prop;
    logic fn unit(a: Self) -> @(Self::join(a, Self::empty()) === a);
    logic fn comm(a: Self, b: Self) -> @(Self::join(a,b) === Self::join(b,a));
    logic fn assoc(a: Self, b: Self, c: Self)
        -> @(Self::join(Self::join(a,b),c) === Self::join(a,Self::join(b,c)));
    logic fn valid_empty() -> @Self::valid(Self::empty());
    logic fn valid_part(a: Self, b: Self, p: @Self::valid(Self::join(a,b)))
        -> @Self::valid(a);
}
```

Join is total. Its algebraic laws hold on **all** descriptions, including invalid
ones. One canonical absorbing `Conflict` is often useful; validity ignores no
malformed alternative. Neither cancellation nor decidable validity is required.
All equations use intrinsic sameness `===`, not an overridable equivalence.
There is no axiom that individually valid pieces compose validly.

The semantic model records, for each instance, a finite multiset of holdings.
Its join is valid. A live token contributes exactly one holding; aliases of a
token contribute no additional holding. Protected bridge authority also counts.
Moving a token preserves its holding; consuming transforms replace holdings;
abandonment removes a holding, justified by `valid_part`. Outstanding borrows
prevent incompatible use of the same token through Rust's ownership rules.
No user-visible runtime ledger or identity counter is required.

The theorem to mechanize is preservation of this invariant by each primitive,
plus the adequacy of mapping Rust token ownership to these holdings. The algebra
laws alone do not establish that mapping. A proof that a copied description is
valid cannot register a live holding.

### 3. Core API

The declarations and postconditions are in [the proposed resource chapter](../../spec/resources.md).
This table gives the ownership behavior. Proof arguments remain explicit
ordinary parameters; result evidence uses the existing meta channel.

| Operation | Inputs and required evidence | Output and meaning |
|---|---|---|
| `create` | Description `a`, proof `valid(a)` | One token holding `a` at a fresh instance |
| `split` | Owned token `p`, descriptions `a,b`, proof `held(p) === join(a,b)` | Two tokens of the same instance, holding `a,b`; consumes `p` |
| `join` | Two owned tokens and same-instance proof | One token holding their join; consumes both |
| `update` | Owned token, new description, proof of frame-preserving update | Replacement token at the same instance |
| `validate_owned` | Two owned tokens and same-instance proof | Both exact tokens returned, and compatibility |
| `validate_exclusive` | Two `&mut` tokens and same-instance proof | Compatibility, with both tokens unchanged at loan end |
| `validate_shared` | Two `&` tokens and same-instance proof | Compatibility **or** equal descriptions; no mutation |

A frame-preserving update satisfies
`forall frame. valid(join(old,frame)) ==> valid(join(new,frame))`.
This includes the unit frame. It preserves every possible other holding, not
just a caller's known fragments. A split whose requested join differs from the
old piece is rejected even if both requested pieces are separately valid.

Freshness is generativity over instance creation history, including retired
instances: stale copied IDs must not become valid for a new allocation.
`create` is a runtime operation with an erased logical effect, never a pure
logic function. It does not unfold to a value determined by its arguments.
The initial API does not promise an automatic proof that two arbitrary saved
IDs differ; exposing such evidence is separate from the generativity theorem.
The existing `mint()` supplies no uniqueness and cannot implement this rule.

Shared validation has two semantic cases. Distinct holdings compose validly by
the global invariant and `valid_part`; two references to the same holding have
identical entry descriptions. These cases need no runtime test. Equal
descriptions do not identify the case: two different fractional halves may be
equal. Consequently a caller cannot discard the sameness branch without proof.
Nor can it iterate pairwise validation to infer an arbitrary valid n-way join.

Descriptions are stable while shared references to the tokens live. Permission
updates require ownership or exclusive access. Saving an earlier snapshot does
not enable validation after the corresponding token has moved or changed.

### 4. Arena and fractional use cases

An arena uses `exact(n)` for its root and `lower(i+1)` for a handle. Joining the
two is valid only if `i < n`; their unequal constructors refute the shared
validator's sameness branch. `alloc` must return both the index fact and a proof
that the handle belongs to this arena, and preserve the arena's instance ID.
`get` accepts that explicit proof, or a separate branded API can encode it.
An index in range alone is not an arena-identity proof. A handle already carries
identity through its permission; public observers make it nameable without
exposing the private token. Reallocation preserves the abstract arena identity;
it does not preserve a physical allocation ID.

An idempotent lower-bound description can be duplicated by a proved split. This
does not make the general token `Copy`. Fractional agreement can likewise use
shared validation: compatible shares agree, and equal descriptions agree too.
Full write access still requires the algebra's exclusive/full piece. Read-only
validation grants no permission to write.

### 5. Physical bridges: authority plus correspondence

Generic `create` works for any lawful `R`, including a description used by a
physical bridge, but always at a **new abstract instance**. A bridge creates its
own instance, binds it to the concrete allocation/handle and retains protected
authority. Operations require matching instances and appropriate fragments.
The protected authority is not publicly returned to clients. Its correspondence
predicate must be preserved by the bridge's physical transitions and every
public generic update allowed on client fragments. Mere preservation of
`valid` is not a proof that bytes changed.

For example, an authoritative memory piece fixes which slots contain which
snapshots; client exclusive fragments permit access. A generic client update
cannot change a slot's recorded value while the protected piece still records
the old value: that frame makes the proposed update invalid. The bridge's
`write` changes physical state and the relevant authoritative/client pieces
together. An exclusive ghost-only state without that protected counterpart
would admit arbitrary changes and is unsuitable as a memory bridge.

The bridge must either account for hidden authority after abandonment or retire
the binding so no physical operation can use it again. Dropping a token is not
a theorem that a file was closed or an allocation freed. This initial design is
affine: leaking resources is possible, eventual cleanup is not proved.

**Memory contract inventory (proposed next interface).** Start with one typed
allocation, represented by a safe runtime pointer wrapper and a permission.
Copying the pointer grants no authority. Its logical allocation ID accounts for
provenance/generation, layout, bounds and ZST cases; it is not its integer address.
Slot contents are `Uninit | Init(Snap<T>)`. Memory interfaces need `Snapshot`, not
`Model`, and never allow moving a `T` from a shared observation.

| Primitive | Premise | Normal-return result |
|---|---|---|
| `allocate<T>(cap)` | Supported layout; overflow handled | `Result` containing pointer, matching full permission, all slots uninitialized; failure grants no allocation authority |
| `take(ptr, &mut perm, i)` | Matching live allocation, exclusive initialized slot | Returns the actual `T` with its prior snapshot; marks only slot `i` uninitialized |
| `write(ptr, &mut perm, i, x)` | Matching live allocation, exclusive uninitialized slot | Moves `x` into `i`; records `snap!(x)`; does not drop an old `T` |
| `borrow(ptr, &perm, i)` | Matching initialized readable slot | Shared reference to its value, tied to permission lifetime |
| `borrow_mut(ptr, &mut perm, i)` | Matching exclusive initialized slot | `&mut T`; final state updates `i` with the referent's final snapshot and keeps it initialized |
| `free(ptr, perm)` | Whole allocation/free right, no live loans, every slot uninitialized | Consumes authority and deallocates; no `T` destructor is invoked |

Each operation must preserve every unmentioned slot and allocation metadata.
Fractional slots, slices, relocation, reallocation and heterogeneous allocation
maps are extensions of this inventory, not implicitly supported. Runtime
wrappers must preserve `T`'s lifetimes, variance, drop checking and `Send`/`Sync`
requirements even when `Snap<T>` erases them. A bare `PhantomData<R>` over a
lifetime-free description is insufficient for a memory owner. Conditional
storage must keep runtime `Region<T>` nameable without a blanket `T: Snapshot`
bound; the bridge's certified operations supply the bounds they need.

The inventory is not yet a callable library declaration. Exact failure, panic,
provenance and trait contracts are gated by [physical-bridges](../../issues/resource-physical-bridges.md).
A returned mutable reference needs an additional correspondence argument during
the loan, not only its final equation. While the caller writes through that
reference, the old slot description is not a current-memory observation. The
bridge must suspend or escrow that slot's authority, exclude every competing
physical access to it, preserve unrelated frames, and restore correspondence at
the original loan's end, including after reborrows or caller unwinding. A copied
entry snapshot remains a historical value. This cannot be implemented merely by
putting `final!(x)` in an ordinary ghost field: pending-final restrictions still
apply. Defining and validating this loan interpretation is part of the physical
bridge gate, even for one element; two-element composition is the next gate.
A normal-return equation never proves panic freedom. User destructors/callbacks
need their actual contracts. I01's acquisition abort policy applies where an
invariant-preserving acquisition is used; it does not make all primitives
implicitly abort or promise rollback.

**Files.** A file bridge owns a native handle plus a token. `open` returns an
owner only on success. `duplicate` returns a new handle to the same underlying
file; it cannot promise independent cursors or stable file contents. A
`sync_then_release` operation may return the original owner with an error on
sync failure; successful release via Rust's `File` drop makes no claim that
otherwise unreported close errors did not occur. External writers remain
possible. File-instance identity is not a reusable raw descriptor number.
Recovery and cancellation outcomes belong in the actual API, not in `Resource`.

### 6. Several mutable loans: a concrete proposal, still open

For two initialized distinct indices, propose **one** acquisition that returns
two element references and this single restoration relation:

```text
cells(final(parent)) = old_cells
    .update(i, Init(snap(final(a))))
    .update(j, Init(snap(final(b))))
```

All unrelated cells, length and allocation metadata are unchanged. A library
lemma proves that the two disjoint updates commute and preserve initialization.
The caller freezes entry evidence before acquisition and proves every suspended
invariant immediately on normal return, using that relation. It may not store
the unresolved final sequence in an ordinary ghost field. The parent stays
unavailable until all descendant loans have ended; swapping reference bindings
does not retarget the original loan identities.

This could fit I01 without permitting two acquisitions per proof field, but the
joint final-state elaboration and early-ending reborrows need validation. A
sortedness invariant still cannot be restored for arbitrary writes. Neither a
forgettable guard nor eventual caller cleanup is evidence. The candidate and
its two-loan acceptance test remain [open](../../issues/resource-loan-composition.md).

### 7. Dismantling and destruction: proposal, not an implicit permission

Ordinary Rust forbids moving fields out of a value with `Drop`. Propose a
compiler-generated operation private to the defining module that consumes the
whole owner, suppresses its **outer** destructor exactly once, and transfers all
fields with their entry-snapshot equations. No active borrow may remain. Entry
proofs describe transferred values, not future mutations of those fields.
Transfer itself would run no user code, allocation or destructor; once complete,
ordinary unwind cleanup applies to the transferred fields. Losing a bare token
can leak memory but never authorizes continued access or freeing someone else's
allocation. Pinning is not bypassed.

This would support `Box::into_inner` and consuming iterators. It does **not**
solve `Drop::drop(&mut self)`: that receives a borrow, not ownership. For that
case compare a valid empty/tombstone state with a narrowly defined terminal
destruction rule. Existing `take_out` requires `put` on every normal path and
cannot silently stand for dismantling. No destructor may call verified code or
unwind through an observable broken invariant. These choices, including field
drop order and pinned owners, remain [open](../../issues/resource-owner-dismantling.md).

### 8. Interior state, mutexes and unsafe interoperability

An external cell capability can be read through `&Perm` and written through
`&mut Perm`, with brands or explicit same-instance proofs. This is compatible
with `UnsafeCell` snapshotting to `Unit`: the cell's public snapshot does not
magically acquire its contents. A bridge relates contents to the capability.

A mutex protecting a value whose own proof field states `left + right === 100`
already gets validity from `contracts.invariants.observed`. Directly assigning
`left` breaks existing rules, not a newly discovered mutex rule. A permitted
acquisition uses the existing unwind policy. Poison recovery does not justify
an invalid value. A lock invariant relating several objects outside the
protected value remains the separate shared-invariant problem. This RFC does
not certify arbitrary `Rc`, `Arc`, atomics or lock algorithms.

Safe Rust may move/drop sealed wrappers under the existing export rules. Unsafe
code must additionally preserve resource authenticity and ownership: it must
not duplicate, fabricate or revive live holdings. Merely copying a private ZST's
bits can be memory-safe in Rust while violating this obligation. This global
requirement is stronger than checking a unary proof field on each copy. The
RFC proposes an explicit resource extension to the unsafe assumption; it does
not claim ordinary memory-safety checks or Miri establish it. Until accepted,
no general unsafe interop guarantee for resource wrappers is made.

### 9. Proposed trust delta and implementation gates

These are **proposed entries**, not additions to the active trust registry.
Acceptance must name their exact scope in `design/TRUST.md`; no implementation
may rely on the proposed rules before that step. The physical and dismantling
entries remain gated on their open decisions even if the generic core lands.

| Proposed entry/change | Obligation | Evidence that narrows the trust |
|---|---|---|
| `trusted.resources.core` | Generative creation, mapping runtime ownership to live holdings, atomic logical transitions, stable shared descriptions, validation facts, and protected primitive identity | Kernel-checked multiset model and simulation; compile-fail/alias/foreign-forgery tests |
| `trusted.resources.memory` | Provenance/layout/initialization, actual access and lifetime discipline, exact state correspondence on every supported outcome | Exact contracts, Rust implementation review, Miri in multiple alias models, failure/unwind tests, then verified refinement |
| `trusted.resources.io` | Named handle operations and their correspondence, including errors and external activity limitations | Platform-pinned contracts and fault tests; no blanket facts about file contents |
| Extend `assumed.unsafe.invariants` or add `assumed.resources.unsafe` | Resource wrappers preserve global ownership/authenticity as well as value invariants, including callbacks, drops and exported dependents | An explicit audited boundary; later checking of the relevant unsafe code |
| Extend `trusted.ghost-checks` / `trusted.obligations` / `trusted.export` | No authority from erased descriptions, no logical runtime branching, pending finals stay proof-only; exported interfaces preserve the same restrictions | Negative examples and checking/export consistency tests |
| Dismantling lowering, entry TBD | Consume exactly once, suppress only outer Drop, transfer all fields with correct equations and unwind behavior | Deferred until the owner-dismantling decision; not licensed by this core |

Resource implementations and their laws are checked library code. Users cannot
register primitive implementations by imitating a name or attribute. Primitive
facts are attached by definition identity. A source-bodyless declaration outside
the designated core is not evidence. Mechanization must include failure paths,
abandonment and protected bridge holdings, not just the finite spike models.

## Rules

Only the generic core is proposed as spec rules here. Physical interfaces,
multi-loan restoration and dismantling remain design candidates with open tests.

| Rule | Examples |
|---|---|
| `resources.tokens` | `litmus/resources/move-token.accept.lc`, `litmus/resources/copy-token.reject.lc`, `litmus/resources/snapshot-is-not-token.reject.lc` |
| `resources.algebra` | `litmus/resources/concrete-exclusive.accept.lc`, `litmus/resources/valid-part.accept.lc`, `litmus/resources/valid-parts-do-not-compose.reject.lc` |
| `resources.transforms` | `litmus/resources/split-join.accept.lc`, `litmus/resources/frame-update.accept.lc`, `litmus/resources/create-valid.accept.lc`, `litmus/resources/create-without-validity.reject.lc`, `litmus/resources/join-without-instance.reject.lc`, `litmus/resources/split-without-equation.reject.lc`, `litmus/resources/update-without-frame-proof.reject.lc`, `litmus/resources/create-in-logic.reject.lc`, `litmus/resources/create-is-not-deterministic.reject.lc` |
| `resources.validation` | `litmus/resources/shared-alias.accept.lc`, `litmus/resources/shared-different.accept.lc`, `litmus/resources/owned-validation.accept.lc`, `litmus/resources/strong-exclusive.accept.lc`, `litmus/resources/shared-is-not-strong.reject.lc`, `litmus/resources/exclusive-alias.reject.lc` |

## Interactions

| Area | Effect |
|---|---|
| Types | `Resource` descriptions logical; `Perm<R>` runtime, non-Copy ZST. Snapshot carriers and primitive constructors remain controlled. Conditional storage and physical auto-traits are gates. |
| Propositions and proofs | Ordinary copyable proofs describe holdings; only live tokens validate them. Model capture does not replace snapshot-based contracts. No meta inputs. |
| Ownership and mutation | rustc checks token moves/loans. Generic validation does not prove separation of arbitrary shared aliases. I01 remains the invariant rule. |
| Erasure and runtime behavior | Description computations and proofs erase; token ownership remains in Rust's types. Physical operations still run. Acquisition abort costs remain as already specified. |
| Rust interoperability | Existing logical-data/export restrictions retained. Global resource authenticity needs an explicit unsafe assumption; memory safety alone is insufficient. |
| Diagnostics | Identify moved token, missing same-instance/compatibility/frame proof, attempted snapshot-to-token conversion, or unsupported physical bridge. Do not suggest copying a permission. |
| Trust model | Proposed delta above; no active entries added by this draft. |

## Alternatives

- **A new linear logical mode.** Could erase whole resource containers and give
  richer ghost control flow. It adds another ownership system; the tested ZST
  subset should establish the need before committing to it.
- **Only bespoke tokens.** Smaller first implementation, but repeats split,
  update and validation machinery across memory, arenas and external resources.
  Concrete bridges are still needed under the generic design.
- **Unconditional shared compatibility.** Unsound for `(&p, &p)` when `p` is
  exclusive. Strong owned/exclusive forms remain useful.
- **General borrowed-separation evidence now.** More expressive, but unnecessary
  for the arena and agreement tests. The disjunctive rule has a simpler theorem.
- **Partial join or equality modulo invalid states.** Reasonable algebra choices,
  but total join with laws on invalid states gives ordinary logical functions
  and avoids silently using unsound reassociation. Canonical Conflict helps.
- **Treat the physical token as arbitrary ghost state.** Rejected: generic
  updates could claim a write or open without performing it. Protected authority
  and a physical correspondence theorem are essential.

## Prior art

[Verus PPtr](https://verus-lang.github.io/verus/verusdoc/vstd/simple_pptr/index.html)
separates pointers from tracked permissions. This proposal tests Rust-owned ZST
tokens instead of a tracked logical mode.
[Iris resource algebras](https://iris-project.org/)
motivate validity, composition, authoritative state and frame-preserving updates;
this is a first-order, non-step-indexed subset, not a claim to provide Iris's
shared-invariant machinery. Rust ownership and `UnsafeCell` supply the runtime
constraints that the physical bridge must respect.

## Unresolved questions

- [Resource algebra and unsafe boundary](../../issues/permission-resource-algebra.md):
  mechanized adequacy, exact primitive trust and resource-aware external assumptions.
- [Physical bridges](../../issues/resource-physical-bridges.md): full memory/IO
  signatures, provenance, panic/error paths and ownership markers.
- [Multiple loans](../../issues/resource-loan-composition.md): joint final states
  and an acceptance test for two disjoint elements under one invariant.
- [Owner dismantling](../../issues/resource-owner-dismantling.md): consuming owners,
  Drop, pinning and terminal-state invariants.
- [Permissioned pointers](../../issues/permissioned-pointers.md) retains the wider
  work on interior state, shared invariants and collections. No issue is closed
  merely because its Rust representation compiled.
