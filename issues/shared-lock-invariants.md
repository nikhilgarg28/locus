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

## Directions to compare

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
This issue remains open: authorization to test is not adoption of the complete
concurrent resource semantics or a blanket Send/Sync rule.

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

Before closure, review the exact lock/guard/poison/wait contracts, concrete
physical permission auto-trait policy, resource adequacy across threads and
proof-dependent exports. The algebra has finite tests, not kernel proofs;
the .lc files remain unverified. VISION's concurrency scope and the active trust
registry are unchanged. General invariant-bearing guards and atomic protocols
remain alternatives for a later motivating example.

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
