# Shared and lock invariants spanning payloads and resources

- **Kind:** decision
- **Status:** open
- **Blocks:** I16 lock protocols beyond a protected value's own validity

## Question

How should a lock or shared protocol protect a relation between its payload and
other objects or resource fragments, and when must that relation be restored?
[I15](dynamic-borrow-guards.md) covers valid payloads and temporary access only.
It does not permit acquiring a guard, breaking a broader relation, and assuming
Drop repairs it.

## Adopted direction; exact contracts remain open

The owner approved approach 1 and the reviewed fixed-predicate framing after
the spike. The architecture is settled for this discussion: package protected
state and resources into one certified payload, use existing invariant/edit
rules, and encapsulate guards where callers need persistent identity. This
issue stays open for the exact contracts and adequacy obligations below; no
further general Rust spike is needed before moving to I17.

Permission Send/Sync is declared per capability, with the physical bridge
justifying its actual access. The default grants neither Send nor Sync;
Unpin and unwind-safety traits are separate questions. For an owning memory
capability with Box-like access, use T: Send for transfer and T: Sync for shared
access. A user Resource implementation's algebraic laws alone cannot grant
physical thread access. These declarations must be protected from forgery and
preserved by lowering despite erasure. No active trust entry is added here.

## Alternatives considered

1. Package all protected state and resources into one sealed payload where
   existing invariant, acquisition and edit rules suffice. Identify which use
   cases this already solves before introducing a new opening protocol.
2. Offer a scoped operation that must establish the relation before releasing
   access, with an explicit policy for unwind, reentrancy and nonlocal exits.
   This needs precise semantics; closure contracts are not silently assumed.
3. Offer first-class invariant-bearing guards. Specify restoration obligations,
   forgotten guards, poison/recovery, callbacks and concurrent interference.
   A guard destructor is not by itself a proof of the missing relation.

Distinguish a permanently leaked access right from an invalid state later
observable through another path. Mutex poisoning is a signal, not a proof that
recovery yields a value satisfying an arbitrary shared relation. Existing
payload proof-field guarantees remain unchanged.

## What it must preserve

- Non-forgeable resource authority and correspondence; no global mutable logical
  content oracle or pending final value stored as ordinary data.
- Exact ownership of all resources participating in a relation and framing of
  accesses that can affect it, including other threads and external activity.
- A clear release/recovery contract on every supported exit path. No assumption
  that Drop runs after forget; no normal-return facts on an unwind.
- Runtime APIs, Send/Sync and lock behavior justified independently of erased
  facts. The existing Cell and RefCell studies do not establish concurrency.

## Authorized experiment and review boundary

The owner authorized testing direction 1. The
[locked-resource spike](../spikes/locked-resources/REPORT.md) and
[Locus workload](../studies/locked-resources/README.md) exercise a buffer's
authoritative length inside a Mutex, with lower-bound fragments outside it.
The subsequent owner review adopts the direction above. Complete concurrent
resource semantics and exact lock contracts remain open; the tests do not
establish them.

The results support using the payload's existing proof fields and `edit!`:
poison recovery must observe a valid payload, not an arbitrary repaired
relation. Condvar wait ends the incoming guarded access and reacquires current
state; it supplies no unchanged-content or readiness promise. Forget blocks
ordinary locking but does not preclude exclusive `get_mut` or `into_inner`.

Resource updates remain frame-preserving. Authority growth and fragment
weakening can be independent; holding the mutex does not permit shrinking an
authority below a possible external lower fragment. Saved observations remain
historical. Actual access needs a live owner and matching instance. A native
mutex permits whole-payload replacement, so cross-acquisition identity requires
encapsulation or renewed same-instance evidence.

The encoding test accepts Send-but-not-Sync state under Arc<Mutex<_>>. A memory
authority's transfer/sharing restrictions must follow its actual access, even
when its description is erased. This is not blanket Send/Sync for Perm<R>.

Before closure, review the exact lock/guard/poison/wait contracts, the encoding
and justification of physical permission auto-trait declarations, resource
adequacy across threads and proof-dependent exports. The algebra has finite tests, not kernel proofs;
the .lc files remain unverified. VISION's concurrency scope and the active trust
registry are unchanged. General invariant-bearing guards and atomic protocols
remain alternatives for a later motivating example.

## Fixed-predicate lock contract: next implementation boundary

The first concrete target is a predicate fixed at construction:

```text
P(state) = location(state.auth) === arena_id
```

Here arena_id is a frozen logical value. Construction establishes P; acquisition
must return evidence of P; every supported mutation, release, recovery and
exclusive-access path preserves it. A later release/reacquisition may change
the payload, but must preserve this specific predicate. Exact signatures and
their justification remain open, not inferred from encapsulation alone.

The recommended wrapper exposes certified state operations, not unrestricted
mutable access to the whole state. Owning the wrapper does not automatically
expose the private inner mutex's get_mut or into_inner. Whole-wrapper moves and
swaps make identity follow the original instance, not a variable name. Any
deliberate reset or extraction API must state its identity/handle consequences.

A logical identity may be stored in the wrapper. The missing fact is the link
to the payload hidden behind a Unit snapshot. A guard wrapper's privacy prevents
client replacement but does not itself supply that logical link. Candidate
implementations are a generative brand or a justified fixed-predicate lock
bridge. A lifetime parameter alone is not a brand: creation, invariance and
non-forgeability must tie it to one instance. Handles may be stored in dynamic
collections within a brand's scope; escape and heterogeneous brands are the
restrictions. Connecting the brand to resource identity still needs justification.

The scope is predicates over the protected payload and frozen logical
parameters. Authenticated external fragments additionally rely on the resource
algebra. An invariant about another independently mutable object's current state
needs a protocol covering that object's mutations too. Its saved snapshot is
historical. Arbitrary externally changing state is not covered automatically,
and no global mutable observation oracle is introduced.

For the spike's lower-bound algebra, shrinking authority fails frame preservation
even when no fragments actually remain: lower(n) is a possible compatible frame
for exactly(n). Supporting shrink requires a stronger ownership protocol or a
different algebra, not merely checking current fragment counts under the mutex.

### Required proof and elaboration cases

- Construct, acquire, append, release and reacquire the same arena; preserve the
  fixed identity while allowing contents to change. An append contract explicitly
  preserves identity, rather than only binding its newest handle to the result.
- Keep established payload validity through poison recovery, forget and all
  exposed exclusive recovery paths. No guarantee rests on a destructor running.
- Reject replacing authority with another instance, escaping unrestricted
  mutation, or forgetting a guard after breaking the fixed predicate.
- Reject using an external object's saved snapshot as its current state.
- Check branded-handle storage within the scope and rejection of mixing brands;
  separately justify the correspondence between brand and resource identity.
- Mechanize resource ownership transfer and mutex memory visibility; test
  generated guard/capture/edit lowering once it exists. Existing Rust/Miri tests
  do not check these propositions.

## Log

### 2026-11-29, next policy discussion after I15

The owner approved separating payload validity from invariants relating it to
other objects. Record I16 explicitly as the next discussion. No direction here
is adopted and no lock primitive or additional trust entry is activated.

### 2026-11-29, owner authorizes I16 spike

> Go for it if you want to do a spike

Added the locked-resource experiment and separate Locus candidate crate. Rust
tests cover threads, fragments, panic/poison, protected abort, forgetting,
Condvar handoff, whole-state replacement and concrete auto-trait boundaries.
The report distinguishes finite algebra checks and Miri runs from proof of
the logical or concurrent resource semantics. Keep I16 open pending review of
the result and its explicit threading/bridge gates.

### 2026-11-29, owner accepts the reviewed direction

> Good - I'm okay with it. What do you want to do next - do some spike for this or lock it up and go to the next item

Record approach 1, per-capability Send/Sync, encapsulated guards, and the
fixed-predicate framing with the reviewed qualifications. The architectural
choice is settled. Keep this issue open for exact library contracts and
concurrent adequacy, including the identity predicate linking wrapper and
protected authority. Do not repeat a general Rust spike: the next validation
must address logical contracts, their proof and actual lowering. Resume the
discussion with I17's Rc/Arc shared-ownership protocol.
