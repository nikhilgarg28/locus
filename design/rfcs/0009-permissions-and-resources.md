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

**Owner decision, 2026-11-29 (shape/content architecture).** After the destructor
and stamped-content experiments, the owner chose a minimal base layer over
allocation identity/layout, initialization and authority, without a Snapshot or
Model bound on the element type. Content observations use explicit frozen typed
state, conditionally available under the required observation evidence. Version
stamps are not part of this base contract without a demonstrated framing need.
This chooses the architecture; it does not claim a checked generic Drop body or
activate a physical trust entry. The first target is sized T/default allocation;
DSTs, custom allocators and full loan restoration remain separate gates.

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

For memory, protected authority fixes initialization/access state and, when
content observations are supported, ties explicit typed content state to the
physical values. A generic client update cannot invent a write or clear a live
slot: it must remain valid against the protected frame. The physical operation
updates bytes and corresponding authority/content state together. Mere resource
validity or matching initialization is not a content-correspondence proof.

The bridge must either account for hidden authority after abandonment or retire
the binding so no physical operation can use it again. Dropping a token is not
a theorem that a file was closed or an allocation freed. This initial design is
affine: leaking resources is possible, eventual cleanup is not proved.

**Memory contract inventory (proposed next interface).** Start with one typed
allocation, represented by a safe runtime pointer wrapper and a permission.
Copying the pointer grants no authority. Its logical allocation ID accounts for
provenance/generation, layout, bounds and ZST cases; it is not its integer address.
The **base** slot description is `Uninit | Init`, with no per-write version
stamp and no element snapshot. It is available for every native element type in
the supported allocation interface. The exact scope is initially sized T and
the default allocator. Copying initialization facts does not copy authority.

| Primitive | Base premise | Base normal-return result |
|---|---|---|
| `allocate<T>(cap)` | Supported layout; overflow handled | Pointer and matching whole authority, every slot uninitialized; failure grants no authority |
| `take(ptr, &mut perm, i)` | Matching live allocation, exclusive initialized slot | Returns actual T; marks only i uninitialized |
| `write(ptr, &mut perm, i, x)` | Matching allocation, exclusive uninitialized slot | Moves x into i and marks it initialized; no old T is dropped |
| `borrow(ptr, &perm, i)` | Matching initialized readable slot | Shared reference tied to authority lifetime; shape preserved |
| `borrow_mut(ptr, &mut perm, i)` | Matching exclusive initialized slot | Mutable element reference; slot remains initialized when the original loan completes |
| `free(ptr, perm)` | Whole allocation/free right, no live loans, all slots uninitialized | Retires binding and deallocates; invokes no T destructor |
| Combined destruction | Whole authority, initialized prefix, remainder uninitialized, no loans | Drops elements in place, releases allocation; exiting-unwind behavior is a separate bridge obligation |

Each operation preserves unmentioned slots and allocation metadata. Destruction
uses only these base obligations, so conditional evidence cannot rescue native
resource validity. Rust execution tests establish the representation works for
closures and foreign values; they do not prove these Locus obligations.

The **content** description is explicit typed data such as
`Seq<Slot<Snap<T>>>`, with `Slot<S> = Uninit | Init(S)`. Supported operations have
conditional content certificates, initially for T:StableSnapshot, over that data.
They relate write to the entry snapshot of x, take/shared borrow to the observed
slot, and a mutable loan to its final referent snapshot. They never move a T out
of a shared logical observation. Models are optional abstractions above this.
A public total observer on hypothetical snapshots still owes its validity policy.

Content state may be stored in an owner's ghost field or a private content token.
Its runtime marker must remain nameable without T:Snapshot; normalization to the
typed logical contents requires the bound. The base invariant and destruction
must not read or require that conditional state. If base authority and content
use separate carriers, a binding/correspondence invariant must connect them:
a frozen sequence and matching shape alone cannot manufacture current authority.
Construction and mutation must preserve that authenticated correspondence even
inside the defining module. Private fields alone do not provide it: the module
could otherwise construct a matching instance ID with fabricated contents.
The chosen direction does not yet settle conditional field storage or internal
refined proof annotations. Those gates already exist for wrapped collections.

No global accessor maps a location or version into arbitrary typed content.
Such an accessor with generic recording contracts is refuted by the diagonal
below. Pure functions may capture earlier frozen typed observations. Type
checking must expose recursive dependencies through generated snapshots,
associated types, aliases and deferred carriers before enforcing strict
positivity; harmless-looking Rust markers are not evidence of logical positivity.

Fractional slots, slices, relocation, reallocation and heterogeneous allocation
maps remain extensions. Runtime owners retain T's lifetimes, drop checking and
Send/Sync restrictions; observation erasure introduces no T:'static bound.
A sized single-element descriptor should need no capacity word and preserve the
Option niche on the supported representation; DST/custom-allocator layouts are
separate. The typed-content experiment is in
[spikes/typed-content](../../spikes/typed-content/README.md); it is evidence, never
an implementation dependency.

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

### 6. Several mutable loans and iterators: reviewed direction, exact rules open

The [grouped-loan design](../grouped-mutable-loans.md) develops this candidate
into four milestones: existing fixed-group slice APIs; concrete slice IterMut
and enumerate; full traversal/zip proofs through the conditional-annotation
milestone; then independently split permissions. This records the converged
review direction, not implemented rules or activation of trusted contracts.

For two initialized distinct indices, propose **one** acquisition that returns
two element references and this single restoration relation:

```text
typed_cells(final(parent)) = old_typed_cells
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

Target slice get_disjoint_mut with integer indices and const N, and split_at_mut,
split_first_mut and split_last_mut, preserving each API's actual Result/Option
or panic behavior. General ranges need the library's overlap predicate.
HashMap's array of optional references and overlapping-key panic are different
and need map-policy contracts. One whole permission remains lent for the group;
this does not silently make exclusive content fragments independently splittable.

This could fit I01 without permitting two acquisitions per proof field, but the
joint final-state elaboration and early-ending reborrows need validation. An
inner split ends at its own reborrow endpoint; later writes to the intermediate
half contribute to its outer final value. Equal lifetime spellings do not merge
those endpoints. A sortedness invariant still cannot be restored for arbitrary
writes. Neither a forgettable guard nor eventual caller cleanup is evidence.
The candidate and acceptance tests remain [open](../../issues/resource-loan-composition.md).

For IterMut, distinguish yielded loans from the remaining region. next and
next_back transfer disjoint elements; into_slice transfers the remaining region
as a new slice loan. Ending the iterator does not end already yielded loans.
Resolution is a logical fact at an established end of access, not a destructor
callback or an assumption at the last textual use. Moves, aliases, implicit
Drop and unwind cleanup count: a container destructor can mutate its stored
iterator after its last explicit use. Direct forget of slice IterMut can
abandon remaining access while yielded loans persist; it does not justify a
blanket resolution rule for arbitrary shared containers. Lifetime parameters
are access constraints, not runtime cleanup events.

The owner adopted the [iterator framing/cleanup policy](../../issues/iterator-loan-resolution.md):
retain what applicable contracts and framing justify, using rustc's borrow and
drop-use facts. Compiler-established inert cleanup under declared bounds adds
no runtime mutation, but does not preserve consumed authority or itself end
other access. Unknown cleanup loses affected content facts; field destructors
count even without a custom outer Drop. Base facts are scoped to a borrowed
slice's live parent, and normal-return contracts do not justify unwind facts.
The [canonical record](../grouped-mutable-loans.md#adopted-framing-and-cleanup-policy)
states the generic, adapter and separation qualifications. Exact translation
and proof-only certificates remain in
[loan-composition work](../../issues/resource-loan-composition.md). Each supported adapter needs a
traversal contract; enumerate is the initial target, zip of disjoint slices with
unequal lengths joins full loop verification. Delivered pairs need not equal
each child's consumption history. Unknown adapters receive no automatic
preservation fact. No pending final sequence or even a standalone Prop that
contains pending finals becomes ordinary logical data.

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
cannot silently stand for dismantling. No destructor may expose a broken whole
owner to verified code or unwind through an observable broken invariant. The
candidate terminal-cleanup protocol permits valid field-level operations, with
whole-owner observation disabled after destructive access is granted; its full
flow-sensitive checks and unwind argument are still under review. These choices, including field
drop order and pinned owners, remain [open](../../issues/resource-owner-dismantling.md).

### 8. Interior state, mutexes and unsafe interoperability

An external cell capability can be read through `&Perm` and written through
`&mut Perm`, with brands or explicit same-instance proofs. This is compatible
with `UnsafeCell` snapshotting to `Unit`: the cell's public snapshot does not
magically acquire its contents. A bridge relates contents to the capability.

**Owner-adopted cell architecture (not an activated bridge).** After the
experiment and identity clarification, the owner settled I14. The stdlib wrapper
is recorded in [the cell study](../../studies/cell-wrapper/README.md)
and tested independently by [the Rust spike](../../spikes/cell-wrapper/REPORT.md).
Its minimum interface is creation, shared Copy read, exclusive-permission
replacement, and consuming extraction. Base operations have no observation
bound on T; exact content evidence is conditional on `T: StableSnapshot`.
The permission is a non-Copy runtime token, not a meta result. Its frozen content
is an explicit typed description, never a global instance-to-payload accessor.

Cell construction reuses the resource core's fresh authenticated instance,
binding the cell and permission to that same identity. Logical identity may
be represented by a Nat, but its representation grants no authority and the
existing opaque Loc interface is unchanged. Ordinary weak mint still promises
neither equality nor inequality between calls; it is not the source of the
resource freshness theorem. There is no new arbitrary logic-level mint or
independent cell identity service. Equal copyable labels cannot fabricate a
full authenticated permission.

The bridge must authenticate the full content fragment, preserve correspondence
to the actual std Cell, and retire the binding when the cell is destroyed or
consumed. The cell-specific permission maintains a full-holding invariant;
clients cannot extract and abandon its underlying fragment and still call it
full. Descriptions of hypothetical empty pieces return None rather than inventing
a payload. Neither privacy alone nor a user-maintained shadow establishes these
physical facts. This narrows the proposed `trusted.resources.memory` obligation;
it adds no active assumption to TRUST.md.

Ordinary Rust export remains a gate: simply erasing a same-instance proof from
get/replace permits the wrong cell's token. The executable experiment instead
uses scoped brands, which prevent that mix-up but constrain escaping values.
The two APIs are deliberately distinguished; the brand test does not validate
first-class proof-dependent erasure. Unrestricted native Cell aliases are absent.
Consuming native handoff and a fresh return boundary are tested only in Rust.

Replacement does not drop its returned old value. A convenience set performs
replacement and then drops the old value; if that destructor panics, the new
value has already been installed. No normal-return proof is delivered on that
path. The bridge's global correspondence must remain valid nonetheless.
Protected base-instance projections, conditional storage, actual proof checking
and the complete physical implementation remain
[physical-bridge gates](../../issues/resource-physical-bridges.md#cell-wrapper-follow-up-from-settled-i14).
I15's [dynamic borrow guard policy](../../issues/dynamic-borrow-guards.md) is also
settled; its implementation is retained in
[guard validation](../../issues/refcell-guard-validation.md).

**Owner-adopted first RefCell version (not activated library support).** Specific
Ref/RefMut designations observe the protected payload: their snapshot is Snap<T>
under the required observation bound, and Model forwards to T's Model where
available. Capturing the guard executes no Deref/DerefMut. Other user-defined
Deref types gain no such designation. Capture requires readable access and is
suspended where a conflicting mutable reborrow prevents it.

The actual library Deref/DerefMut methods get contracts connecting their returned
references to the guard observation. Existing loan identities and endpoint rules
apply to explicit and implicit reborrows. `final!` continues to name mutable
reference bindings, not owning guards. A direct assignment through a guard needs
no manually named reborrow: after normal completion, with the required framing,
its temporary loan connects the new observation to the value's pre-move snapshot.
Old-value destruction is part of assignment; an unwind supplies no normal-return
equation. Pending final values remain proof-only.

Shared guard observations are stable under StableSnapshot; exclusive guards
permit changes through their established access. Separate acquisitions have no
automatic continuity. get_mut and into_inner allow ordinary exclusive/owned
reasoning, but cannot recover contents from a Unit cell snapshot. The payload's
own validity remains enforced throughout. Drop releases the actual guard borrow;
forget does not. No unconditional panic-freedom evidence accompanies borrow or
borrow_mut in this version; recommend the fallible forms and error handling,
without excluding later stronger evidence.

Designated observation registration, conditional generic evidence, exact library
contracts, capture/reborrow lowering and the bounded validation spike remain
open. The designations need explicit trust accounting before activation, as does
the physical bridge. Guard projections/splitting are follow-up library work.
The next policy is [shared/lock invariants](../../issues/shared-lock-invariants.md)
(I16), beyond a protected payload's own validity.

A mutex protecting a value whose own proof field states `left + right === 100`
already gets validity from `contracts.invariants.observed`. Directly assigning
`left` breaks existing rules, not a newly discovered mutex rule. A permitted
acquisition uses the existing unwind policy. Poison recovery does not justify
an invalid value. A lock invariant relating several objects outside the
protected value remains the separate shared-invariant problem. This RFC does
not certify arbitrary `Rc`, `Arc`, atomics or lock algorithms.

**I16 experiment, not activated concurrency support.** The owner authorized
testing a packaged-state approach in the
[locked-resource spike](../../spikes/locked-resources/REPORT.md), with separate
[Locus candidate programs](../../studies/locked-resources/README.md). A buffer's
authoritative length and shape proof live inside one Mutex payload; clients
hold lower-bound fragments. Ordinary shared validation supplies compatibility
or sameness, with distinct descriptions excluding sameness. A protected edit
updates the buffer and authority together. Growth and fragment weakening are
frame-preserving; holding the lock alone cannot justify incompatible shrinking.

The Rust experiment exercises real threads, poison recovery, forgetting,
Condvar waits and Send/Sync boundaries. It supports this architecture without
establishing the concurrent live-holdings theorem. Mutex<State> can be shared
when State is Send even if State is not Sync. A physical permission must retain
the transfer/sharing restrictions of the access it grants; no blanket auto-trait
rule for Perm<R> follows from zero-sized erasure. Guard observations, mutex
memory visibility and token movement across threads require explicit contracts
and an adequacy argument before activation.

Condvar wait consumes guarded access, permits interference and reacquires;
neither old contents nor readiness follows from its return. Poison errors can
carry a held guard, whose payload validity relies on the ordinary invariant
rules rather than poison status. Forgetting a guard prevents ordinary locking
but does not exclude exclusive get_mut or consuming into_inner. A generic mutex
also permits replacing its whole payload, including resource identity. A fragment
can be reused only with a live matching authority; persistent identity needs
encapsulation or renewed evidence. Frozen observations remain historical.

These findings narrow [I16](../../issues/shared-lock-invariants.md), which stays
open. They add no active trust and do not change VISION's deferral of concurrency
proof support. The exact physical and lock contracts, kernel resource proofs,
conditional evidence, edit elaboration and export restrictions remain gates.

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

**Joint consistency review requirement (owner-approved).** Trusted constructors,
updates and observation contracts must have a joint consistency argument. They
must not let user-defined logical values feed back through trusted observations
in a way that defeats positivity or totality. Fresh names, opaque representations
and individually plausible contracts do not establish this. Review equations,
relations, observer methods and universal world-indexed interfaces together,
including their higher-order clients and the lifetime of every exposed fact.
This is a requirement on a proposed trust argument, not a new axiom.

The rejected stamped lookup illustrates the obligation. For a stable payload
holding `f: logic fn(Version)->Nat`, define:

```text
diagonal(v) = match stored<Payload>(v) {
    None => 0,
    Some(p) => p.f(v) + 1
}
```

A trusted write of `Payload{f:diagonal}` that returns k and asserts
`stored<Payload>(k) = Some(Payload{f:diagonal})` gives
`diagonal(k) = diagonal(k)+1`. The function has no syntactic recursion and changes
no shared state. Freshness, Maybe lookup and StableSnapshot do not prevent the
contradiction. Restricting stored payloads to first-order data would still need
a precise definition and consistency argument, not merely an insertion-order
story: expressions can consult the global interpretation before insertion.
Explicit typed content is the chosen direction; no first-order global-accessor
stopgap is adopted. No claim is made that every other trusted interface has
already been audited against this checklist.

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
- [Native destruction](../../issues/resource-native-drop-evidence.md): the base
  architecture is chosen; native proof checking and descriptor lowering remain.
- [Typed content](../../issues/resource-stamped-contents.md): conditional storage,
  correspondence and expanded positivity; the global lookup candidate is refuted.
- [Multiple loans](../../issues/resource-loan-composition.md): joint final states
  for fixed groups, recursive split endpoints and invariant preservation.
- [Iterator resolution policy](../../issues/iterator-loan-resolution.md) is settled;
  [loan composition](../../issues/resource-loan-composition.md) retains exact
  endpoints, yielded descendants, cleanup translation and adapter certificates.
- [Interior-state capabilities](../../issues/interior-state-capabilities.md) (I14)
  is settled architecturally; physical bridges retains implementation gates.
- [Dynamic borrow guards](../../issues/dynamic-borrow-guards.md) (I15) is settled;
  [guard validation](../../issues/refcell-guard-validation.md) retains exact
  designations, contracts, lowering and the bounded spike.
- [Shared/lock invariants](../../issues/shared-lock-invariants.md) (I16): relations
  beyond the protected payload's own validity, with release and recovery.
- [Owner dismantling](../../issues/resource-owner-dismantling.md): consuming owners,
  Drop, pinning and terminal-state invariants.
- [Permissioned pointers](../../issues/permissioned-pointers.md) retains the wider
  work on interior state, shared invariants and collections. No issue is closed
  merely because its Rust representation compiled.
