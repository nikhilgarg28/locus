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

## Log

### 2026-11-29, next policy discussion after I15

The owner approved separating payload validity from invariants relating it to
other objects. Record I16 explicitly as the next discussion. No direction here
is adopted and no lock primitive or additional trust entry is activated.
