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


# Annotated candidate Locus source

# Candidate Locus programs: generic permissions and resources

These are exploratory source files, not compiler-checked programs. See REPORT.md for primitive assumptions, open gates, and measured results. Proof holes are obligations, not successful proofs.

## locus/src/arena.lc

```locus
use super::resource::*;
use super::slots::*;
use locus::collections::Vec;

pub struct Arena<T> {
    items: Vec<T>,
    root: Perm<Slots>,
    shape: @(held(snap!(root)) === exactly(Vec::<T>::elements(snap!(items)).len())),
}
// Conditional well-formedness of this proof field without T:Snapshot on the
// runtime struct is an existing storage/lowering gate, not solved by Perm<R>.
pub struct Handle {
    index: usize,
    lower: Perm<Slots>,
    bound: @(held(snap!(lower)) === at_least(index+1)),
}
// No borrow of Arena is stored in Handle: push/reallocation remain possible.

#[verified]
pub fn duplicate(h:Handle) -> (a:Handle,b:Handle) # {
    same_index: @(snap!(a).index === snap!(h).index && snap!(b).index === snap!(h).index),
} {
    let Handle{index,lower,bound}=h;
    let dup=lower_dup(index+1);
    let (left,right)=split(lower,at_least(index+1),at_least(index+1),_);
    (Handle{index,lower:left,bound:_},Handle{index,lower:right,bound:_}) # { same_index:_ }
}

// Public logical identity observers avoid exposing private token fields in the
// caller's proof argument. A handle already carries identity through lower.
pub logic fn arena_id<T:Snapshot>(a:Snap<Arena<T>>) -> Loc { location(a.root) }
pub logic fn handle_arena(h:Snap<Handle>) -> Loc { location(h.lower) }
pub logic fn handle_index(h:Snap<Handle>) -> Nat { h.index.as_nat() }

// This is the read-only bound-acquisition part of get. It uses the proposed
// shared primitive and an explicit same-arena proof; no separation witness.
#[verified]
pub fn lookup_bound<T:Snapshot>(a:&Arena<T>,h:&Handle,
    same_arena:@(arena_id(snap!(a)) === handle_arena(snap!(h)))) # {
    in_range:@(handle_index(snap!(h)) < Vec::<T>::elements(snap!(a.items)).len()),
} {
    let shape=a.shape;
    let bound=h.bound;
    validate_shared(&a.root,&h.lower,same_arena);
    let in_range=lower_from_shared(Vec::<T>::elements(snap!(a.items)).len(),handle_index(snap!(h)),_);
    () # { in_range }
}

// Remaining library method body obligations, deliberately left OPEN:
// push: take the old root, push to items, prove grow(n), update/split root,
//       restore shape. Needs invariant opening / empty-slot or dismantle support.
//       Export the new handle's arena identity and preserve the arena's identity.
// get(&self,&Handle,same_arena): use lookup_bound, then certified indexing.
//       The full Locus typing/proof remains unchecked; shared compatibility
//       itself no longer needs a general separation mechanism.
// The executable Rust arena uses invariant generative brands and a private
// constructor instead. It does NOT prove this value-indexed Locus get body.
```

## locus/src/file.lc

```locus
use super::resource::*;
use locus::Opaque;

#[derive(Logical)]
pub enum FileState { Closed, Open }
pub struct FilePiece; // logical resource with protected external authority

pub struct FileOwner {
    raw: Opaque<std::fs::File>,
    access: Perm<FilePiece>,
}
// Raw snapshots to Unit. A permission may describe the handle's validity and
// identity; it does NOT make the file's contents or cursor stable under aliases.
pub logic fn is_open(f:Snap<FileOwner>) -> Prop;
pub logic fn handle_id(f:Snap<FileOwner>) -> Nat;
pub logic fn underlying_file(f:Snap<FileOwner>) -> Nat;

// Declarations specify a candidate bridge; errors are real runtime results.
pub fn open(path:&std::path::Path) -> (r:Result<FileOwner,std::io::Error>) # {
    live: @(match snap!(r) { Ok(f)=>is_open(f),Err(_)=>True }),
};

pub fn duplicate(f:&FileOwner) -> (r:Result<FileOwner,std::io::Error>) # {
    shared_file: @(match snap!(r) {
        Ok(g)=>is_open(g) && underlying_file(g) === underlying_file(snap!(f)),
        Err(_)=>True,
    }),
};
// Must NOT promise independent cursor or identical immutable file contents.

// The executable bridge first syncs; failure returns the owner. Success drops
// std::File, whose close errors are not exposed. It promises release of this
// handle, not successful POSIX close/flush under every platform error policy.
pub fn sync_then_release(f:FileOwner)
    -> (r:Result<(),(FileOwner,std::io::Error)>) # {
    retry: @(match snap!(r) { Ok(_)=>True,Err((g,_))=>is_open(g) && handle_id(g) === handle_id(snap!(f)) }),
};

#[verified]
pub fn close_or_keep(f:FileOwner) -> (r:Result<(),FileOwner>) # {
    retry: @(match snap!(r) {Ok(_)=>True,Err(g)=>is_open(g)}),
} {
    match sync_then_release(f) {
        Ok(())=>Ok(()) # {retry:_},
        Err((still_open,_error))=>Err(still_open) # {retry:_},
    }
}
// OPEN: describe precise IO error/cancellation outcomes and unsafe/native escape.
// Rejected semantic candidate: generic update(Closed,Open) authorizes read(fd).
// The finite algebra explicitly exhibits that update WITHOUT opening a file.
```

## locus/src/lib.lc

```locus
// Prospective Locus crate. No Locus compiler has checked these programs.
// No meta inputs and no new resource sort: Perm<R> is an ordinary runtime type.
// Semicolon-only primitive declarations describe CANDIDATE trusted contracts;
// they are not approved axioms or an assertion that these declarations compile.
// Proof holes `_` are obligations, NOT claims that today's proof search solves them.
pub mod resource;
pub mod slots;
pub mod memory;
pub mod arena;
pub mod file;
pub mod protected;
```

## locus/src/memory.lc

```locus
use super::resource::*;
use locus::logic::{Seq, Maybe};

// Logical initialized/uninitialized state. Snap<T> is the precise observation;
// T's Model is neither required nor sufficient for memory correspondence.
#[derive(Logical)]
pub enum Slot<S: Logical> { Uninit, Init(S) }
pub struct Ptr<T>; // runtime pointer; copied addresses grant no authority
pub struct AllocationId; // logical, provenance-aware identity; not a bare address
pub struct HeapPiece<T>; // logical resource: disjoint slot authority + free right
// OPEN: typed versus heterogeneous heap algebra and authoritative correspondence.

pub struct Region<T> {
    ptr: Ptr<T>,
    len: usize,
    cap: usize,
    permission: Perm<HeapPiece<T>>,
}
// No Snapshot/Model bound on the runtime declaration. Conditional ghost storage
// is a lowering gate where HeapPiece<T>'s description includes Snap<T>.

pub logic fn cells<T: Snapshot>(r: Snap<Region<T>>) -> Seq<Slot<Snap<T>>>;
pub logic fn initialized<T: Snapshot>(r: Snap<Region<T>>,i:Nat) -> Prop {
    exists |v:Snap<T>| cells(r).get(i) === Maybe::Some(Slot::Init(v))
}

// CANDIDATE memory bridge contracts: assume one correct correspondence model.
// Runtime alloc failures, pointer/permission matching and deallocation authority
// must be specified separately; no generic create can authorize Ptr access.
pub fn take<T:Snapshot>(r:&mut Region<T>,i:usize,p:@initialized(snap!(r),i))
    -> (x:T) # {
    old_value: @(cells(snap!(r)).get(i) === Maybe::Some(Slot::Init(snap!(x)))),
    removed: @(cells(snap!(final!(r))) === cells(snap!(r)).update(i,Slot::Uninit)),
};

pub fn write<T:Snapshot>(r:&mut Region<T>,i:usize,x:T,
    vacant:@(cells(snap!(r)).get(i) === Maybe::Some(Slot::Uninit))) # {
    written: @(cells(snap!(final!(r))) === cells(snap!(r)).update(i,Slot::Init(snap!(x)))),
};

// A concrete proof-program client: move one element between distinct owned
// regions. Runtime moves, not cloning, preserve its full snapshot.
#[verified]
pub fn transfer<T:Snapshot>(src:&mut Region<T>,dst:&mut Region<T>,i:usize,j:usize,
    occupied:@initialized(snap!(src),i),
    vacant:@(cells(snap!(dst)).get(j) === Maybe::Some(Slot::Uninit))) # {
    moved: @(cells(snap!(final!(dst))).get(j) === cells(snap!(src)).get(i)),
    removed: @(cells(snap!(final!(src))).get(i) === Maybe::Some(Slot::Uninit)),
} {
    let x # { old_value, removed } = take(src,i,occupied);
    write(dst,j,x,vacant);
    () # { moved: _, removed: _ }
}

// An escaped &mut T lends the initialized VALUE, not Slot<T> or Maybe<T>.
// Lending a slot would permit a caller to replace it with Uninit.
pub fn borrow_mut<T:Snapshot>(r:&mut Region<T>,i:usize,p:@initialized(snap!(r),i))
    -> (x:&mut T) # {
    initial: @(cells(snap!(r)).get(i) === Maybe::Some(Slot::Init(snap!(x)))),
    restored: @(cells(snap!(final!(r))) === cells(snap!(r)).update(i,Slot::Init(snap!(final!(x))))),
};

// Two loans are a deliberate OPEN interface gate. The desired equation is
// old.update(i,Init(snap!(final!(a)))).update(j,Init(snap!(final!(b)))), i != j.
// Rust checks the corresponding lifetime encoding. Locus has no accepted
// general rule here for restoring all enclosing invariants and simultaneous loans.
```

## locus/src/protected.lc

```locus
use super::resource::*;

// Native Mutex can hold a sealed value with a non-Copy permission. That fact
// alone does not give an invariant-opening protocol or a poison recovery law.
pub struct AccountPair<R:Resource> {
    left: u64,
    right: u64,
    access: Perm<R>,
    balance: @(left + right === 100),
}

// Intentionally blocked target program, not an accepted Locus implementation:
// let mut guard = mutex.lock()?;
// guard.left = 20;      // temporarily violates balance
// may_panic();          // std Mutex poisons and unlocks
// guard.right = 80;
//
// CORRECTION after Claude's review: the direct assignment above is ALREADY
// REJECTED by contracts.invariants.assignment. For AccountPair with balance as
// a proof field, ordinary replacement must prove the new invariant; admitted
// acquisition obeys contracts.invariants.acquisition-unwind. Thus recovery of
// an observable AccountPair gives a valid AccountPair, under the existing
// library/unsafe boundary assumptions. No new poison rule is needed for it.
// The Rust probe stores an ordinary tuple with no Locus balance proof field.
// It explains the need for those restrictions, not a hole in accepted rules.
// A lock invariant about an external resource or relation NOT represented by
// the protected value's proof fields still needs a separate opening protocol.
//
// A safe restricted client increments a plain counter while holding its guard.
// It demonstrates transporting the resource, not verifying an invariant protocol.
// First-order shared invariants and atomics remain separate design work.
```

## locus/src/resource.lc

```locus
// Generic descriptions are ordinary logical data. Live Perm values are not.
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

// Private, generative identity. Representation/creation is a primitive gate.
// A Nat from mint() does not supply the required freshness guarantee.
#[derive(Logical)]
pub struct Loc { serial: Nat } // private representation; not a runtime handle

pub struct Perm<R: Resource> {
    instance: Loc, // logical field, erased; R is fixed by Perm's type
    piece: R,        // logical field, erased
}
// No Copy, Clone, Default, public constructor, or destructor. Runtime size is zero.
// Compiler-generated snapshots remain closed. These are free observers, not
// user implementations or inherent methods on generated snapshot types.
pub logic fn location<R: Resource>(p: Snap<Perm<R>>) -> Loc { p.instance }
pub logic fn held<R: Resource>(p: Snap<Perm<R>>) -> R { p.piece }

pub logic fn permits_update<R: Resource>(old: R, new: R) -> Prop {
    forall |frame: R| R::valid(R::join(old,frame)) ==> R::valid(R::join(new,frame))
}

// CANDIDATE foundational interface; these operations need one resource
// soundness theorem. They are not definable merely by constructing private Perm.
pub fn create<R: Resource>(piece: R, valid: @R::valid(piece)) -> (p: Perm<R>) # {
    description: @(held(snap!(p)) === piece),
};
// ADDITIONAL semantic requirement: location(p) is fresh globally. The signature
// above alone does not express that requirement. This is an open trust gate.

pub fn split<R: Resource>(p: Perm<R>, a: R, b: R,
    parts: @(held(snap!(p)) === R::join(a,b))) -> (left: Perm<R>, right: Perm<R>) # {
    same_instance: @(location(snap!(left)) === location(snap!(p))
                 && location(snap!(right)) === location(snap!(p))),
    pieces: @(held(snap!(left)) === a && held(snap!(right)) === b),
};

pub fn join<R: Resource>(a: Perm<R>, b: Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) -> (p: Perm<R>) # {
    description: @(location(snap!(p)) === location(snap!(a))
        && held(snap!(p)) === R::join(held(snap!(a)),held(snap!(b)))),
};

pub fn update<R: Resource>(p: Perm<R>, next: R,
    allowed: @permits_update(held(snap!(p)),next)) -> (q: Perm<R>) # {
    description: @(location(snap!(q)) === location(snap!(p)) && held(snap!(q)) === next),
};

// Owned validation avoids the alias hole and returns the exact holdings.
pub fn validate_owned<R: Resource>(a: Perm<R>, b: Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b))))
    -> (aa: Perm<R>, bb: Perm<R>) # {
    restored: @(snap!(aa) === snap!(a) && snap!(bb) === snap!(b)),
    compatible: @R::valid(R::join(held(snap!(a)),held(snap!(b)))),
};

// A strong borrowed version can require two &mut tokens, even though it changes
// no state. Rust then rejects aliasing. Keep it for unconditional composition.
pub fn validate_exclusive<R: Resource>(a: &mut Perm<R>, b: &mut Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) # {
    compatible: @R::valid(R::join(held(snap!(a)),held(snap!(b)))),
    unchanged: @(snap!(final!(a)) === snap!(a) && snap!(final!(b)) === snap!(b)),
};

// Claude's proposed weaker read-only interface (not an adopted primitive).
// Both operands must reference actual live tokens with stable entry descriptions.
// Distinct holdings give validity; two aliases give identical descriptions.
pub fn validate_shared<R: Resource>(a: &Perm<R>, b: &Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) # {
    compatible_or_same: @(R::valid(R::join(held(snap!(a)),held(snap!(b))))
                        || held(snap!(a)) === held(snap!(b))),
};
// No identity test runs. This supplies a disjunction, not which case occurred.
// Equal descriptions do not establish aliasing: distinct halves may be equal.
// The UNCONDITIONAL shared conclusion remains refuted by validate_shared(&p,&p).
```

## locus/src/slots.lc

```locus
use super::resource::*;
use locus::logic::Maybe;

#[derive(Logical)]
pub enum Slots {
    Piece { exact: Maybe<Nat>, lower: Nat },
    Conflict,
}
pub logic fn exactly(n: Nat) -> Slots { Slots::Piece {exact:Maybe::Some(n),lower:0} }
pub logic fn at_least(n: Nat) -> Slots { Slots::Piece {exact:Maybe::None,lower:n} }
pub logic fn max(a: Nat,b: Nat) -> Nat { if a < b {b} else {a} }

impl Resource for Slots {
    logic fn empty() -> Self { at_least(0) }
    logic fn join(a: Self,b: Self) -> Self {
        match (a,b) {
            (Self::Conflict,_) | (_,Self::Conflict) => Self::Conflict,
            (Self::Piece{exact:Maybe::Some(_),..},Self::Piece{exact:Maybe::Some(_),..}) => Self::Conflict,
            (Self::Piece{exact:Maybe::Some(n),lower:x},Self::Piece{exact:Maybe::None,lower:y}) =>
                Self::Piece{exact:Maybe::Some(n),lower:max(x,y)},
            (Self::Piece{exact:Maybe::None,lower:x},Self::Piece{exact:e,lower:y}) =>
                Self::Piece{exact:e,lower:max(x,y)},
        }
    }
    logic fn valid(a: Self) -> Prop {
        match a {
            Self::Conflict => False,
            Self::Piece{exact:Maybe::None,..} => True,
            Self::Piece{exact:Maybe::Some(n),lower:k} => k <= n,
        }
    }
    // These are ordinary proof obligations over ALL logical Slots values.
    // The Python finite model validates a bounded analogue, not these theorems.
    logic fn unit(a:Self) -> @(Self::join(a,Self::empty()) === a) { _ }
    logic fn comm(a:Self,b:Self) -> @(Self::join(a,b) === Self::join(b,a)) { _ }
    logic fn assoc(a:Self,b:Self,c:Self)
        -> @(Self::join(Self::join(a,b),c) === Self::join(a,Self::join(b,c))) { _ }
    logic fn valid_empty() -> @Self::valid(Self::empty()) { _ }
    logic fn valid_part(a:Self,b:Self,p:@Self::valid(Self::join(a,b))) -> @Self::valid(a) { _ }
}

pub logic fn grow(n:Nat) -> @permits_update(exactly(n),Slots::join(exactly(n+1),at_least(n+1))) { _ }
pub logic fn lower_dup(n:Nat) -> @(Slots::join(at_least(n),at_least(n)) === at_least(n)) { _ }
pub logic fn lower_in_range(n:Nat,i:Nat,
    p:@Slots::valid(Slots::join(exactly(n),at_least(i+1)))) -> @(i < n) { _ }

pub logic fn lower_from_shared(n:Nat,i:Nat,
    p:@(Slots::valid(Slots::join(exactly(n),at_least(i+1)))
        || exactly(n) === at_least(i+1))) -> @(i < n) {
    // Proof obligation: Some(n) !== None eliminates the second disjunct;
    // apply lower_in_range to the first. Not a checked proof-search result.
    _
}
```


# Executable Rust source

## src/arena.rs

```rust
//! Grow-only arena: handles do not borrow the Vec, so growth is allowed.
//! Brands stand in for Locus's logical instance-identity proofs.
use crate::Perm;
use std::marker::PhantomData;
type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;
pub struct Slots<'id>(Brand<'id>);
pub struct Arena<'id, T> {
    items: Vec<T>,
    permission: Perm<Slots<'id>>,
    brand: Brand<'id>,
}
pub struct Handle<'id> {
    index: usize,
    permission: Perm<Slots<'id>>,
    brand: Brand<'id>,
}

pub fn with_arena<T, R>(f: impl for<'id> FnOnce(Arena<'id, T>) -> R) -> R {
    f(Arena {
        items: Vec::new(),
        permission: Perm::after_contract(),
        brand: PhantomData,
    })
}
impl<'id, T> Arena<'id, T> {
    pub fn push(&mut self, value: T) -> Handle<'id> {
        let index = self.items.len();
        self.items.push(value); // if this panics no handle is produced
        let _ = &mut self.permission; // Locus: grow authoritative length, split lower bound
        Handle {
            index,
            permission: Perm::after_contract(),
            brand: PhantomData,
        }
    }
    pub fn get(&self, handle: &Handle<'id>) -> &T {
        let _ = (&self.permission, &handle.permission);
        // SAFETY: only push constructs handles, indices never removed, brands match.
        unsafe { self.items.get_unchecked(handle.index) }
    }
}
impl<'id> Handle<'id> {
    /// In the algebra, lower-bound pieces are idempotent. Duplication is explicit.
    pub fn duplicate(self) -> (Self, Self) {
        let index = self.index;
        (
            self,
            Self {
                index,
                permission: Perm::after_contract(),
                brand: PhantomData,
            },
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_survive_growth_and_duplicate_by_a_law() {
        with_arena(|mut arena| {
            let h = arena.push(String::from("first"));
            for i in 0..256 {
                arena.push(i.to_string());
            }
            let (h1, h2) = h.duplicate();
            assert_eq!(arena.get(&h1), "first");
            assert_eq!(arena.get(&h2), "first");
        });
    }
}
```

## src/cell.rs

```rust
//! Alternative to value-indexed identity proofs: generative Rust brands.
//! This is a restrictive executable encoding, not a proposed Locus requirement.
use crate::Perm;
use std::cell::UnsafeCell;
use std::marker::PhantomData;

type Invariant<'id> = PhantomData<fn(&'id ()) -> &'id ()>;
pub struct CellResource<'id, T>(Invariant<'id>, PhantomData<T>);
pub type CellPerm<'id, T> = Perm<CellResource<'id, T>>;
pub struct PCell<'id, T> {
    value: UnsafeCell<T>,
    brand: Invariant<'id>,
}

pub fn with_cell<T, R>(
    value: T,
    f: impl for<'id> FnOnce(PCell<'id, T>, CellPerm<'id, T>) -> R,
) -> R {
    f(
        PCell {
            value: UnsafeCell::new(value),
            brand: PhantomData,
        },
        Perm::after_contract(),
    )
}
impl<'id, T> PCell<'id, T> {
    pub fn get<'a>(&'a self, _: &'a CellPerm<'id, T>) -> &'a T {
        // SAFETY: only writes require the matching token exclusively.
        unsafe { &*self.value.get() }
    }
    pub fn get_mut<'a>(&'a self, _: &'a mut CellPerm<'id, T>) -> &'a mut T {
        // SAFETY: unique invariant-brand token; all access is tied to its borrow.
        unsafe { &mut *self.value.get() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_authority_controls_interior_mutation() {
        with_cell(3, |cell, mut permission| {
            let alias = &cell;
            *alias.get_mut(&mut permission) = 10;
            assert_eq!(*cell.get(&permission), 10);
        });
    }
}
```

## src/file.rs

```rust
//! Real file handles, not a claim that file contents are stable.
//! Ordinary std::fs operations provide the executable bridge. A Locus version
//! needs designated contracts for these operations, NOT generic ghost updates.
use crate::Perm;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub enum OpenHandle {}
pub struct FileOwner {
    file: File,
    permission: Perm<OpenHandle>,
}
impl FileOwner {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        Ok(Self {
            file,
            permission: Perm::after_contract(),
        })
    }
    pub fn write_all(&mut self, data: &[u8]) -> io::Result<()> {
        self.file.write_all(data)
    }
    pub fn seek(&mut self, position: u64) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(position)).map(|_| ())
    }
    pub fn read_byte(&mut self) -> io::Result<u8> {
        let mut byte = [0];
        self.file.read_exact(&mut byte)?;
        Ok(byte[0])
    }
    pub fn duplicate(&self) -> io::Result<Self> {
        // New handle, NOT a new independently positioned file. Tokens need a
        // handle identity and possibly an additional shared-file identity.
        Ok(Self {
            file: self.file.try_clone()?,
            permission: Perm::after_contract(),
        })
    }
    pub fn sync_then_release(self) -> Result<(), (Self, io::Error)> {
        self.sync_then_release_with(File::sync_all)
    }
    fn sync_then_release_with(
        self,
        sync: impl FnOnce(&File) -> io::Result<()>,
    ) -> Result<(), (Self, io::Error)> {
        if let Err(error) = sync(&self.file) {
            return Err((self, error));
        }
        let Self { file, permission } = self;
        let _ = permission;
        drop(file); // std File::drop does NOT report close errors.
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Temp(std::path::PathBuf);
    impl Temp {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!(
                "locus-perm-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            )))
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    #[test]
    fn sync_failure_returns_the_live_owner() {
        let path = Temp::new();
        let mut f = FileOwner::open(&path.0).unwrap();
        f.write_all(b"abc").unwrap();
        let error = f.sync_then_release_with(|_| Err(io::Error::other("injected sync failure")));
        let (mut f, _) = error.err().unwrap();
        f.seek(0).unwrap();
        assert_eq!(f.read_byte().unwrap(), b'a');
        assert!(f.sync_then_release().is_ok());
    }
    #[test]
    fn duplicate_handles_share_the_cursor() {
        let path = Temp::new();
        let mut a = FileOwner::open(&path.0).unwrap();
        a.write_all(b"abc").unwrap();
        a.seek(0).unwrap();
        let mut b = a.duplicate().unwrap();
        assert_eq!(a.read_byte().unwrap(), b'a');
        assert_eq!(b.read_byte().unwrap(), b'b');
    }
    #[test]
    fn handle_authority_does_not_freeze_external_contents() {
        let path = Temp::new();
        let mut a = FileOwner::open(&path.0).unwrap();
        a.write_all(b"a").unwrap();
        a.seek(0).unwrap();
        let mut external = OpenOptions::new().write(true).open(&path.0).unwrap();
        external.write_all(b"z").unwrap();
        external.flush().unwrap();
        assert_eq!(a.read_byte().unwrap(), b'z');
    }
}
```

## src/lib.rs

```rust
//! Rust encodings, NOT a Locus verifier or a production permission library.
//! The logical algebra is exercised separately in validation/algebra.py.
#![deny(unsafe_op_in_unsafe_fn)]

pub mod arena;
pub mod cell;
pub mod file;
pub mod memory;
pub mod protected;
pub mod resource;

use std::marker::PhantomData;

/// Erased checking carrier. No public constructor, Copy, Clone, or destructor.
/// In Locus this would have private logical identity and piece fields.
/// R is a marker here; this Rust type does NOT check any resource algebra law.
pub struct Perm<R> {
    marker: PhantomData<R>,
}

impl<R> Perm<R> {
    pub(crate) fn after_contract() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

pub enum Exclusive {}

/// Checking-only source of a fresh abstract holding. Not memory authority.
pub fn fresh_exclusive() -> Perm<Exclusive> {
    Perm::after_contract()
}

/// Rust accepts aliases here. A Locus Validate primitive MUST impose more.
pub fn shared_pair<R>(_: &Perm<R>, _: &Perm<R>) {}
/// Exclusive borrows reject aliasing, but cannot serve all shared-reader APIs.
pub fn exclusive_pair<R>(_: &mut Perm<R>, _: &mut Perm<R>) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carriers_are_zst_and_have_no_drop_glue() {
        assert_eq!(std::mem::size_of::<Perm<Exclusive>>(), 0);
        assert!(!std::mem::needs_drop::<Perm<Exclusive>>());
    }
    #[test]
    fn shared_borrows_do_not_establish_separate_holdings() {
        let p = fresh_exclusive();
        shared_pair(&p, &p); // accepted; NOT a sound two-holding validation
    }
    #[test]
    fn distinct_zst_holdings_can_have_the_same_address() {
        let tokens = [fresh_exclusive(), fresh_exclusive()];
        assert!(std::ptr::eq(&tokens[0], &tokens[1]));
        // Address comparison cannot implement the missing separation proof.
    }
}
```

## src/memory.rs

```rust
//! Initialized-prefix owner over real raw allocation. Its permission is ZST.
//! Safety here follows from this module's private representation and Rust code,
//! not from checking Locus proofs. Raw primitives are deliberately not public.
use crate::Perm;
use std::alloc::{Layout, alloc, dealloc};
use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct Memory<T>(PhantomData<T>);

pub struct Buffer<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
    permission: Perm<Memory<T>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AllocError {
    Layout,
    Exhausted,
}

/// Single initialized allocation: pointer + ZST, with no length/capacity words.
pub struct Owned<T> {
    ptr: NonNull<T>,
    permission: Perm<Memory<T>>,
}
impl<T> Owned<T> {
    pub fn try_new(value: T) -> Result<Self, (AllocError, T)> {
        let layout = Layout::new::<T>();
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: valid nonzero layout, null explicitly returned as failure.
            match NonNull::new(unsafe { alloc(layout) }.cast::<T>()) {
                Some(ptr) => ptr,
                None => return Err((AllocError::Exhausted, value)),
            }
        };
        // SAFETY: fresh aligned allocation (or aligned ZST pointer).
        unsafe {
            ptr.as_ptr().write(value);
        }
        Ok(Self {
            ptr,
            permission: Perm::after_contract(),
        })
    }
    pub fn get(&self) -> &T {
        let _ = &self.permission;
        // SAFETY: initialized owned value, shared owner borrow.
        unsafe { self.ptr.as_ref() }
    }
    pub fn get_mut(&mut self) -> &mut T {
        let _ = &mut self.permission;
        // SAFETY: initialized owned value, exclusive owner borrow.
        unsafe { self.ptr.as_mut() }
    }
    pub fn into_inner(self) -> T {
        // Executable encoding of the unresolved Locus dismantling boundary.
        let owner = std::mem::ManuallyDrop::new(self);
        // SAFETY: consume one initialized value, suppress its owner's destructor.
        let value = unsafe { owner.ptr.as_ptr().read() };
        let layout = Layout::new::<T>();
        if layout.size() != 0 {
            // SAFETY: value moved out; allocation/layout match.
            unsafe {
                dealloc(owner.ptr.as_ptr().cast(), layout);
            }
        }
        value
    }
}
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        // On T::drop panic, leak allocation rather than repeat Drop or free early.
        unsafe {
            self.ptr.as_ptr().drop_in_place();
        }
        let layout = Layout::new::<T>();
        if layout.size() != 0 {
            unsafe {
                dealloc(self.ptr.as_ptr().cast(), layout);
            }
        }
    }
}

impl<T> Buffer<T> {
    pub fn try_with_capacity(cap: usize) -> Result<Self, AllocError> {
        let layout = Layout::array::<T>(cap).map_err(|_| AllocError::Layout)?;
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: layout is nonzero and valid; null is handled.
            NonNull::new(unsafe { alloc(layout) }.cast::<T>()).ok_or(AllocError::Exhausted)?
        };
        Ok(Self {
            ptr,
            len: 0,
            cap,
            permission: Perm::after_contract(),
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn capacity(&self) -> usize {
        self.cap
    }
    pub fn address(&self) -> usize {
        self.ptr.as_ptr() as usize
    }

    pub fn try_push(&mut self, value: T) -> Result<(), (AllocError, T)> {
        if self.len == self.cap {
            let Some(cap) = self.cap.max(1).checked_mul(2) else {
                return Err((AllocError::Layout, value));
            };
            let mut replacement = match Self::try_with_capacity(cap) {
                Ok(b) => b,
                Err(e) => return Err((e, value)),
            };
            // SAFETY: separate allocations; only initialized prefix is copied.
            // The old len is cleared before its owner is dropped. No T is cloned.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    self.ptr.as_ptr(),
                    replacement.ptr.as_ptr(),
                    self.len,
                );
            }
            replacement.len = self.len;
            self.len = 0;
            std::mem::swap(self, &mut replacement);
        }
        // SAFETY: len < cap and slot is uninitialized. This has no T callback.
        unsafe {
            self.ptr.as_ptr().add(self.len).write(value);
        }
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: former last slot initialized, now removed from owned prefix.
        Some(unsafe { self.ptr.as_ptr().add(self.len).read() })
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: initialized prefix, aligned nonnull pointer even for zero size.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// One parent borrow yields two disjoint range carriers. Neither owns free.
    pub fn split_mut(&mut self, mid: usize) -> (Range<'_, T>, Range<'_, T>) {
        assert!(mid <= self.len); // proxy for the Locus bound proof
        let _parent = &mut self.permission;
        let left = self.ptr;
        // SAFETY: mid <= initialized length, hence within/one past allocation.
        let right = unsafe { NonNull::new_unchecked(self.ptr.as_ptr().add(mid)) };
        (
            Range {
                ptr: left,
                len: mid,
                loan: PhantomData,
                permission: Perm::after_contract(),
            },
            Range {
                ptr: right,
                len: self.len - mid,
                loan: PhantomData,
                permission: Perm::after_contract(),
            },
        )
    }
}

/// Lending keeps allocation ownership with Buffer. Even forgetting a Range is
/// harmless: it has no Drop-time restoration duty and lends only initialized T.
pub struct Range<'a, T> {
    ptr: NonNull<T>,
    len: usize,
    loan: PhantomData<&'a mut T>,
    permission: Perm<Memory<T>>,
}
impl<T> Range<'_, T> {
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        let _ = &mut self.permission;
        // SAFETY: private disjoint construction and exclusive borrow of Range.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

impl<T> Drop for Buffer<T> {
    fn drop(&mut self) {
        // If T::drop panics, remaining initialized values and allocation leak.
        // No deallocation occurs under surviving values; no second drop occurs.
        while let Some(value) = self.pop() {
            drop(value);
        }
        let layout = Layout::array::<T>(self.cap).expect("validated layout");
        if layout.size() != 0 {
            // SAFETY: originally allocated with this layout, all values removed.
            unsafe {
                dealloc(self.ptr.as_ptr().cast(), layout);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_owner_borrow_and_consume() {
        let mut p = Owned::try_new(String::from("a")).ok().unwrap();
        p.get_mut().push('b');
        assert_eq!(p.get(), "ab");
        assert_eq!(p.into_inner(), "ab");
        assert_eq!(Owned::try_new(()).ok().unwrap().into_inner(), ());
    }
    #[test]
    fn single_owner_layout_matches_box_on_this_target() {
        assert_eq!(
            std::mem::size_of::<Owned<u32>>(),
            std::mem::size_of::<Box<u32>>()
        );
        assert_eq!(
            std::mem::size_of::<Option<Owned<u32>>>(),
            std::mem::size_of::<Option<Box<u32>>>()
        );
    }
    #[test]
    fn push_pop_growth_and_two_loans() {
        let mut b = Buffer::try_with_capacity(0).unwrap();
        for i in 0..128 {
            b.try_push(i).unwrap();
        }
        let (mut a, mut c) = b.split_mut(65);
        a.as_mut_slice()[1] = 900;
        c.as_mut_slice()[0] = 901;
        assert_eq!(b.as_slice()[1], 900);
        assert_eq!(b.as_slice()[65], 901);
        assert_eq!(b.pop(), Some(127));
    }
    #[test]
    fn noncopy_elements_are_moved_and_dropped_once() {
        use std::cell::Cell;
        struct Count<'a>(&'a Cell<usize>);
        impl Drop for Count<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let count = Cell::new(0);
        {
            let mut b = Buffer::try_with_capacity(1).unwrap();
            for _ in 0..50 {
                assert!(b.try_push(Count(&count)).is_ok());
            }
            drop(b.pop());
            assert_eq!(count.get(), 1);
        }
        assert_eq!(count.get(), 50);
    }
    #[test]
    fn zero_sized_addresses_do_not_identify_allocations() {
        let mut a = Buffer::<()>::try_with_capacity(4).unwrap();
        let b = Buffer::<()>::try_with_capacity(4).unwrap();
        assert_eq!(a.address(), b.address());
        for _ in 0..4 {
            a.try_push(()).unwrap();
        }
        let (mut l, mut r) = a.split_mut(2);
        assert_eq!(l.as_mut_slice().len(), 2);
        assert_eq!(r.as_mut_slice().len(), 2);
    }
    #[test]
    fn forgetting_a_range_does_not_require_ghost_cleanup() {
        let mut b = Buffer::try_with_capacity(2).unwrap();
        b.try_push(1).unwrap();
        b.try_push(2).unwrap();
        let (mut l, r) = b.split_mut(1);
        l.as_mut_slice()[0] = 7;
        std::mem::forget(l);
        std::mem::forget(r);
        assert_eq!(b.as_slice(), &[7, 2]);
    }
    #[test]
    fn allocation_layout_failure_is_recoverable() {
        assert!(matches!(
            Buffer::<u64>::try_with_capacity(usize::MAX),
            Err(AllocError::Layout)
        ));
    }
    #[test]
    fn owner_layout_matches_three_word_vector_on_this_target() {
        assert_eq!(
            std::mem::size_of::<Buffer<u32>>(),
            3 * std::mem::size_of::<usize>()
        );
    }
}
```

## src/protected.rs

```rust
//! A mutex can transport a non-Copy ZST. It does not restore arbitrary invariants.
use crate::{Exclusive, Perm, fresh_exclusive};
use std::sync::Mutex;
pub struct ProtectedCounter {
    inner: Mutex<(u64, Perm<Exclusive>)>,
}
impl Default for ProtectedCounter {
    fn default() -> Self {
        Self {
            inner: Mutex::new((0, fresh_exclusive())),
        }
    }
}
impl ProtectedCounter {
    pub fn increment(&self) {
        let mut g = self.inner.lock().unwrap();
        g.0 += 1;
    }
    pub fn value(&self) -> u64 {
        self.inner.lock().unwrap().0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutex_transfers_exclusive_access_to_the_package() {
        let c = std::sync::Arc::new(ProtectedCounter::default());
        let mut threads = Vec::new();
        for _ in 0..4 {
            let c = c.clone();
            threads.push(std::thread::spawn(move || {
                for _ in 0..250 {
                    c.increment();
                }
            }));
        }
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(c.value(), 1000);
    }
    #[test]
    fn poison_recovery_does_not_reestablish_a_logical_invariant() {
        let m = Mutex::new((50_u32, 50_u32, fresh_exclusive()));
        let result = std::panic::catch_unwind(|| {
            let mut g = m.lock().unwrap();
            g.0 = 20; // intended invariant a+b=100 is now broken
            panic!("before restoring b");
        });
        assert!(result.is_err());
        let g = match m.lock() {
            Ok(_) => panic!("expected poison"),
            Err(e) => e.into_inner(),
        };
        assert_ne!(g.0 + g.1, 100); // counterexample to an unconditional lock contract
    }
    #[test]
    fn forgotten_guard_keeps_authority_unavailable() {
        let m = Mutex::new(fresh_exclusive());
        std::mem::forget(m.lock().unwrap());
        assert!(matches!(
            m.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        ));
    }
}
```

## src/resource.rs

```rust
//! Executable generic API with runtime descriptors (not the ZST lowering).
//! Resource laws must be proved in Locus; this Rust trait cannot enforce them.
//! This module grants NO memory/file authority. No unsafe code is used here.
use std::sync::atomic::{AtomicU64, Ordering};

pub trait Resource: Clone + Eq {
    fn empty() -> Self;
    fn join(a: &Self, b: &Self) -> Self;
    fn valid(&self) -> bool;
}

static NEXT: AtomicU64 = AtomicU64::new(0);
fn fresh() -> u64 {
    let mut old = NEXT.load(Ordering::Relaxed);
    loop {
        let next = old.checked_add(1).expect("audit identity space exhausted");
        match NEXT.compare_exchange_weak(old, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return old,
            Err(actual) => old = actual,
        }
    }
}

pub struct AuditPerm<R: Resource> {
    instance: u64,
    holding: u64,
    piece: R,
}

impl<R: Resource> AuditPerm<R> {
    pub fn create(piece: R) -> Option<Self> {
        if !piece.valid() {
            return None;
        }
        Some(Self {
            instance: fresh(),
            holding: fresh(),
            piece,
        })
    }
    pub fn piece(&self) -> &R {
        &self.piece
    }
    pub fn instance(&self) -> u64 {
        self.instance
    }
    pub fn split(self, a: R, b: R) -> Result<(Self, Self), Self> {
        if R::join(&a, &b) != self.piece {
            return Err(self);
        }
        Ok((
            Self {
                instance: self.instance,
                holding: fresh(),
                piece: a,
            },
            Self {
                instance: self.instance,
                holding: fresh(),
                piece: b,
            },
        ))
    }
    pub fn join(self, other: Self) -> Result<Self, (Self, Self)> {
        if self.instance != other.instance {
            return Err((self, other));
        }
        let piece = R::join(&self.piece, &other.piece);
        if !piece.valid() {
            return Err((self, other));
        }
        Ok(Self {
            instance: self.instance,
            holding: fresh(),
            piece,
        })
    }
    /// A production proof API must establish separation without these IDs.
    pub fn validate_pair(&self, other: &Self) -> bool {
        self.instance == other.instance
            && self.holding != other.holding
            && R::join(&self.piece, &other.piece).valid()
    }
    /// Diagnostic simulator ONLY. Checks precisely the supplied finite frames.
    /// Not the proposed production API: Locus requires forall-frame evidence.
    pub fn update_in_finite_model(self, new: R, frames: &[R]) -> Result<Self, Self> {
        if frames
            .iter()
            .any(|f| R::join(&self.piece, f).valid() && !R::join(&new, f).valid())
        {
            return Err(self);
        }
        Ok(Self {
            instance: self.instance,
            holding: fresh(),
            piece: new,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExclusiveState {
    Empty,
    Own(bool),
    Invalid,
}
impl Resource for ExclusiveState {
    fn empty() -> Self {
        Self::Empty
    }
    fn join(a: &Self, b: &Self) -> Self {
        match (a, b) {
            (Self::Invalid, _) | (_, Self::Invalid) => Self::Invalid,
            (Self::Empty, x) | (x, Self::Empty) => x.clone(),
            _ => Self::Invalid,
        }
    }
    fn valid(&self) -> bool {
        *self != Self::Invalid
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slots {
    Piece { exact: Option<u64>, lower: u64 },
    Invalid,
}
impl Resource for Slots {
    fn empty() -> Self {
        Self::Piece {
            exact: None,
            lower: 0,
        }
    }
    fn join(a: &Self, b: &Self) -> Self {
        match (a, b) {
            (
                Self::Piece {
                    exact: a,
                    lower: al,
                },
                Self::Piece {
                    exact: b,
                    lower: bl,
                },
            ) if a.is_none() || b.is_none() => Self::Piece {
                exact: a.or(*b),
                lower: (*al).max(*bl),
            },
            _ => Self::Invalid,
        }
    }
    fn valid(&self) -> bool {
        match self {
            Self::Invalid => false,
            Self::Piece { exact, lower } => exact.is_none_or(|n| *lower <= n),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shares {
    Empty,
    Piece { quarters: Quarters, value: bool },
    Invalid,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quarters {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
}
impl Resource for Shares {
    fn empty() -> Self {
        Self::Empty
    }
    fn join(a: &Self, b: &Self) -> Self {
        match (a, b) {
            (Self::Invalid, _) | (_, Self::Invalid) => Self::Invalid,
            (Self::Empty, x) | (x, Self::Empty) => x.clone(),
            (
                Self::Piece {
                    quarters: a,
                    value: av,
                },
                Self::Piece {
                    quarters: b,
                    value: bv,
                },
            ) => {
                let q = match *a as u8 + *b as u8 {
                    2 => Some(Quarters::Two),
                    3 => Some(Quarters::Three),
                    4 => Some(Quarters::Four),
                    _ => None,
                };
                match q {
                    Some(q) if av == bv => Self::Piece {
                        quarters: q,
                        value: *av,
                    },
                    _ => Self::Invalid,
                }
            }
        }
    }
    fn valid(&self) -> bool {
        *self != Self::Invalid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_split_join_and_failed_split_preserve_ownership() {
        let half = Shares::Piece {
            quarters: Quarters::Two,
            value: false,
        };
        let p = AuditPerm::create(Shares::Piece {
            quarters: Quarters::Four,
            value: false,
        })
        .unwrap();
        let p = p.split(half.clone(), Shares::Empty).err().unwrap();
        let (a, b) = p.split(half.clone(), half).ok().unwrap();
        assert!(a.validate_pair(&b));
        assert!(!a.validate_pair(&a));
        let whole = a.join(b).ok().unwrap();
        assert_eq!(
            *whole.piece(),
            Shares::Piece {
                quarters: Quarters::Four,
                value: false
            }
        );
    }
    #[test]
    fn arena_lower_bound_can_duplicate() {
        let piece = Slots::Piece {
            exact: None,
            lower: 7,
        };
        let p = AuditPerm::create(piece.clone()).unwrap();
        let (a, b) = p.split(piece.clone(), piece).ok().unwrap();
        assert!(a.validate_pair(&b));
    }
    #[test]
    fn distinct_instances_rejected_and_both_tokens_returned() {
        let a = AuditPerm::create(ExclusiveState::Own(false)).unwrap();
        let b = AuditPerm::create(ExclusiveState::Empty).unwrap();
        let (a, b) = a.join(b).err().unwrap();
        assert_ne!(a.instance(), b.instance());
    }
    #[test]
    fn exclusive_update_is_not_an_external_effect() {
        let frames = [
            ExclusiveState::Empty,
            ExclusiveState::Own(false),
            ExclusiveState::Own(true),
            ExclusiveState::Invalid,
        ];
        let p = AuditPerm::create(ExclusiveState::Own(false)).unwrap();
        let p = p
            .update_in_finite_model(ExclusiveState::Own(true), &frames)
            .ok()
            .unwrap();
        assert_eq!(*p.piece(), ExclusiveState::Own(true)); // no OS operation occurred
    }
}
```
