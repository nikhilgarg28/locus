# Permissioned memory and generic resources: findings

Prepared November 28, revised November 29, 2026 (owner's timezone). Baseline `e8a244a`.
The [review follow-up](REVIEW_FOLLOWUP.md) explains the corrections to shared
validation and the mutex interpretation, with additional finite-model evidence.

## Judgment

Keep **non-Copy ZSTs as the representation baseline**, and investigate a
library-level resource algebra. No tested representation required a new linear
logical sort. Memory, arena and file protocols fit ordinary Rust ownership.

Claude's weaker shared-validation candidate resolves the arena's read-only
compatibility problem without separation evidence. The generic interface still
needs formalization, correspondence with real state, multi-loan composition
and dismantling. Proof-field invariants under mutex recovery are already covered
by existing Locus rules; external lock invariants remain separate work.

Recommended next design step: settle the generic token primitive contracts,
including the weaker shared rule and the external-authority boundary, then write the
permission-core RFC. Do not turn this experiment into new accepted axioms.

## What was actually built and checked

| Evidence | Result | What it establishes |
|---|---|---|
| Rust debug and release | 23 tests pass in each | Executed operational cases and layout observations |
| Rust compile probes | 26/26 expectations match: 17 rejects, 9 accepts | Move/lifetime/brand boundaries and cases rustc deliberately accepts |
| Miri default and Tree Borrows | 23 tests pass in each | No detected UB on those executed paths under those checks |
| Finite resource models | Six algebras, 51,255 law assertions | Laws on the enumerated finite universes, including invalid elements |
| Resource/protocol experiments | 12 pass, including adversarial witnesses | Splitting, updates, validation and physical-correspondence counterexamples |
| Shared-validation follow-up | 9,140 shared calls, 16 fractional-agreement cases, five focused checks pass | The weaker disjunction on the finite models, including aliases |
| Locus source | Seven annotated `.lc` modules | Candidate interfaces, bodies, proof obligations and blockers; **not compiled** |

Stable compiler: rustc 1.100.0 (`0ef1bc386`, 2026-11-09). Miri toolchain:
rustc 1.102.0-nightly (`739adecd4`, 2026-11-24). Exact logs are in
`validation/`. The stable toolchain has no Clippy component; that command was
attempted and did not run. No kernel proof, automatic lowering, native Arc
implementation, or general resource invariant system was tested.

There are three independent implementations, not one proved pipeline:

- The ZST Rust carrier probes ownership/layout. Its private constructors stand
  where Locus would check the resource contracts.
- The Rust `AuditPerm<R>` and Python ledger retain state at runtime so mistakes
  can be observed. They are diagnostic models, not zero-cost production code.
- Real memory/file wrappers enforce executable safety using private ownership,
  runtime checks and/or generative Rust brands. They are **not verified clients
  of the generic algebra**. Establishing that refinement is still required.

## 1. Narrow memory result

`Owned<T>` owns one initialized allocation. It occupies one pointer word;
`Option<Owned<T>>` retains the pointer niche on this target. `Buffer<T>` owns a
raw allocation with an initialized prefix and occupies three words. Their
embedded `Perm<Memory<T>>` is zero-sized and has no Drop glue.

The tests exercise single-owner mutation and consumption, vector growth,
non-Copy element movement and exact drop counts, disjoint mutable ranges,
zero-sized elements, and checked capacity-layout failure. Only initialized
values are lent: callers cannot replace a slot with `Uninit`.

The range representation borrows its parent allocation. rustc rejects both
freeing and growing the owner while a returned range is subsequently used.
Two ranges can be live together. Forgetting a range needs no runtime repair:
the memory already contains the mutation, and no Drop method updates a shadow.

This is a good native representation for Locus's snapshot-derived contents
convention. It does NOT implement the Locus rule that derives the parent's
final snapshot from several outstanding loans. That remains a verifier gate.

`Owned::into_inner` uses `ManuallyDrop` and raw read/deallocation internally.
That implements the runtime behavior, but leaves Locus's precise dismantling
construct or primitive contract unresolved. In the written Drop implementation,
an element destructor panic leaks the remaining allocation/values rather than
repeating a destructor or deallocating surviving data. That policy is stated in
code but the panic/leak path is not exercised by this suite; no no-leak promise
is made. Actual allocator exhaustion is not injected: the failure test is layout
overflow, not an OOM experiment.

### Identity is still a logical obligation

Two nonempty-capacity allocations of `()` have the same dangling numeric
address in the executable probe. Their ownership is nevertheless separate.
`Perm<R>` does not solve allocation identity merely by being non-Copy.

Use a fresh logical allocation instance tied to pointer provenance, not bare
address equality. Retain that identity in the resource description where
needed; public content models can omit it. This spike does not choose a new
snapshot recipe that hides identity from arbitrary containing structs.

The Rust cell/arena use invariant generative lifetime brands to enforce
matching instances without runtime IDs. That is a valid but restrictive
encoding. It is not a solution for arbitrary value-indexed instances collected
in dynamic data structures, nor a proposed requirement that every Locus client
use higher-ranked callback APIs.

## 2. Generic algebra result

The candidate logical interface is a commutative monoid with a validity
predicate and downward validity: `empty`, `join`, `valid`, identity,
commutativity, associativity, valid empty, and valid parts. All equations use
intrinsic sameness `===`. Resource description values are ordinary reusable
logical data; live tokens are not.

The finite experiments cover:

1. Exclusive protocol state.
2. Canonical arena exact-count/lower-bound pieces.
3. Fractional shares with agreement on a stored value.
4. Disjoint slot regions.
5. Authoritative state plus agreeing fragments.
6. A two-key finite ownership map (pointwise product).

Splitting/joining and frame-preserving updates work across these examples.
Arena lower bounds duplicate by an explicit idempotence law. An aggregate
token can surrender a component, update it, and reassemble the aggregate.
This supports the possibility of logical ownership maps without a runtime
`Vec<Perm<_>>`. It does not establish a generic heterogeneous heap encoding.

### Correction to the original arena algebra

The supplied P3 `join` retains the left exact count when both operands have an
exact count, while setting `conflict=true`. Therefore:

```text
join(exactly(1), exactly(2)) = {exact:1, conflict:true, ...}
join(exactly(2), exactly(1)) = {exact:2, conflict:true, ...}
```

These are different descriptions. The all-values commutativity obligation
fails even though both combinations are invalid. A canonical absorbing
`Conflict` fixes the bounded model. The unbounded Nat laws remain explicit
proof obligations in `locus/src/slots.lc`.

## 3. Strong validation needs separation; weaker shared validation does not

A two-holding rule can conclude `valid(join(a,b))` only if it really receives
two holdings. Shared borrowing does not establish this:

```text
validate_shared(&p, &p) // Rust accepts the two arguments
```

For an exclusive piece, the proposed conclusion is false. The finite ledger
rejects this using holding IDs, but a production ZST cannot rely on runtime
addresses: two distinct tokens in a ZST array have the same address too.

The original unconditional shared rule is still refuted. Claude's additional
candidate instead returns `valid(join(a,b)) || a === b`. With aliases, the
second disjunct holds. With distinct holdings, the first follows from the
global valid-resource invariant and validity of parts. No runtime alias test is
required. Both inputs refer to actual live tokens with stable descriptions.

The API shapes have different costs:

| Shape | Evidence | Limitation |
|---|---|---|
| Consume both tokens, return both plus proof | Rust ownership rejects using one token twice | Cannot move them out of shared owners |
| Borrow both with `&mut`, leave them unchanged | rustc rejects the same token twice | Requires exclusive access for a logically read-only operation |
| Borrow both with `&`, return compatibility OR description sameness | Sound for aliases and distinct holdings | Clients must handle both disjuncts; no unconditional compatibility or ownership count |
| Borrow both with `&` plus separation evidence | Could give the stronger result | Not needed for the arena or fractional-agreement acceptance tests |

In the arena, the root's exact count is `Some(n)`, while the handle's is `None`.
Their descriptions cannot be the same, so the weaker rule yields compatibility
and the desired bound. For positive fractional shares, either disjunct gives
agreement on the stored value. The follow-up checks 9,140 shared calls in finite
valid ledgers. Full Locus checking and owner adoption remain pending.

The same resource-instance premise remains essential. The handle already has
identity in its `lower` token, but the API must expose the connection through
public observers and a proof parameter, or a brand. The candidate source now
contains a read-only `lookup_bound` with that explicit premise. Equal pieces
alone do not establish same instance or same holding.

## 4. A generic update is not a real-world operation

For the exclusive-state algebra, `Closed -> Open` is frame preserving: a held
exclusive piece has no compatible nonempty peer. Both executable models allow
that ghost update without a file being opened.

Consequently `Perm<Open>` cannot certify an actual OS handle simply because
its piece says `Open`. `create` makes a fresh abstract instance; it does not
attach authority to an existing file descriptor or memory allocation.

The authoritative model gives a useful boundary. A protected authoritative
piece agrees with user fragments. A user holding only a fragment cannot change
its state incompatibly with that authority. A real operation that owns the
relevant authority and fragment can transition them together.

The finite example verifies compatibility before/after that joint transition.
It does not prove correspondence with a syscall. Establishing and maintaining
that correspondence belongs to the memory/IO bridge, and its authority cannot
be publicly obtainable through generic `create` or `update`.

Recommendation: expose generic creation for fresh abstract resources; keep
machine-bound authorities protected; name the operation contracts that connect
resource transitions to actual effects. Do not treat a private ZST alone as a
proof of that correspondence. No separate language-level token type is needed:
fresh logical instances keep generic creation disjoint from a bridge's existing
physical instances, even when they share a Resource description type.

## 5. File resources work, with smaller promises than immutable contents

The file workload exercises actual `std::fs::File` operations. Opening creates
an owner; duplicate returns another real handle; synchronize/release consumes
it, or returns the owner on synchronization failure. A deliberate injected
sync failure demonstrates ownership recovery.

Two concrete counterexamples constrain the contract:

- `try_clone` handles share the cursor in this environment. Reading through
  one changes where the other reads next. Different handle identities do not
  imply independent underlying state.
- A separately opened writer changes contents observed by our live owner.
  Handle authority does not freeze the external file.

Track handle identity separately from shared underlying state. Promise an
open/access-authorized handle, not a stable whole-file model, unless a stronger
external protocol establishes it.

`sync_then_release` deliberately does not claim successful OS close reporting:
Rust's `File::drop` does not expose close errors. A richer close primitive needs
a platform-specific contract about success/error, descriptor reuse, and whether
the handle remains usable. An affine token also does not prove eventual close;
forgetting it is permitted. Drop policy and liveness are separate questions.

## 6. Interior mutability and protected resources

`PCell` uses `UnsafeCell<T>` and a separate ZST permission. Reads borrow the
permission, writes borrow it exclusively. Wrong brands and writing while a
read reference remains live are rejected by rustc. No unrestricted native
mutation interface is exposed.

A native `Mutex` can transport a sealed non-Copy permission between critical
sections. Four threads perform 1,000 total increments successfully. Forgetting
a guard leaves the mutex unavailable: it does not magically return authority.

The poison-recovery test uses a plain Rust tuple with no Locus proof field.
It exposes a broken `left+right=100` relation after an unwind. As Claude noted,
the original interpretation overstated this: for `AccountPair` whose `balance`
is a proof field, the direct write is already rejected by
`contracts.invariants.assignment`. Whole replacement proves a valid new value;
named acquisition enforces preservation and its existing unwind-abort rule.
`contracts.invariants.observed` protects later observation/recovery. The test
motivates those rules; it is not a gap in them.

What remains open is a lock invariant not represented by the protected value's
proof fields, such as a relation to an external resource. Its opening/release
protocol is separate work, as are native RefCell/Rc/Arc, fractional reclamation
and atomics. No new mutex-poison policy is required for the existing proof-field
case under the established trust boundary.

## 7. Answers to the original memory-core questions

| Original question | Answer from this spike | Remaining decision/proof |
|---|---|---|
| Representation | ZST non-Copy carrier works for all tested layouts | No universal equivalence with a new resource sort proved |
| Identity/provenance | Numeric addresses fail, including for ZST storage | Freshness and precise provenance-aware pointer relation |
| Observed state | Initialized prefix supports native Box/Vec; descriptions can include exact snapshots | General holes, typed heap composition and correspondence theorem |
| Primitive API | Allocate, write/take, borrow/split, move and release have executable routes | Complete contracts, allocator errors, and minimal trusted set |
| Multiple loans | Rust lifetime encoding works for two disjoint ranges | Locus final-value/invariant composition; not settled by I01 alone |
| Destruction | Runtime dismantling works using ManuallyDrop; panic can conservatively leak | Accepted dismantling/Drop rule and outcome contracts |
| Shared resources | Tokens fit native packages; proof-field invariants already protected | External lock invariants and fractional/atomic protocols |
| Rust interop | Sealed tokens move through native Cell/Mutex; markers retain auto-trait restrictions | Safe export restrictions, primitive trusted boundary, layout transfer; Buffer Send/Sync deliberately not added |
| Standard APIs | Source workload uses ordinary functions and explicit proof arguments | Certified indexing/replacement/Drop APIs and standard Box privileges |
| Trust | Resource soundness and physical correspondence are separate obligations | RFC + kernel/memory-model argument; no new accepted trust here |

## 8. Answers to the generic Perm<R> questions

| Question | Result |
|---|---|
| Can it go beyond memory? | Yes for the tested abstract arena/protocol algebras and file wrappers |
| Can all resource rules be ordinary library traits? | Description laws can; token primitives/freshness still need a foundational meaning |
| Can a resource author mint arbitrary authority? | They must not construct live tokens directly; proving an algebra is not machine authority |
| Is the proposed five-rule API sufficient? | Weaker shared validation resolves the tested read-only gap; full contracts and physical correspondence remain |
| Is a new ghost sort required? | No tested case requires one; native-shaped meta interfaces remain a separate ergonomic benefit |
| Can splitting avoid runtime containers? | A finite aggregate ownership map works in the model; arbitrary heterogeneous heaps remain open |
| Can snapshots prove exclusivity? | No. Descriptions are copyable and do not count live holdings |
| Does affine ownership enforce eventual cleanup? | No; forgetting tokens is accepted |

## Recommendations, not new decisions

1. Keep the ZST baseline. Make `Resource` a logical interface and `Perm<R>` a
   sealed affine runtime type; use intrinsic sameness for its laws.
2. Add the weaker shared-validation candidate alongside strong owned/exclusive
   validation. It handles arena bounds and fractional agreement without a new
   separation mechanism; keep same-instance evidence explicit. Formalization
   and owner adoption remain pending.
3. Separate abstract resource creation from physical resource authorities.
   Prove the generic transition theorem once; specify each physical bridge.
4. Carry exact initialization/content observations in the memory protocol, with
   an allocation identity that is not a numeric address. Use models for public
   content abstraction, not to manufacture authority.
5. Resolve multi-loan final-state composition, owner dismantling and invariant
   release on unwind before claiming a verified native collection library.
6. Keep meta inputs and first-class erased permission sorts out of this spike.
   Revisit them if the explicit ZST API is the demonstrated blocker.

## Limits

No `.lc` source was typechecked or kernel-checked. Finite enumeration does not
prove the unbounded Resource laws. No accepted lowering was implemented; no
runtime-cost/assembly benchmark was run beyond layout assertions. No injected
real OOM, destructor-panic test, concurrent reclaimer, custom allocator, external
close error, native Arc, or complete generic heap algebra was built. Existing
accepted litmus outcomes and trust entries are unchanged.
