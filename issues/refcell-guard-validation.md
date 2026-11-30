# Validate designated RefCell guard observations and contracts

- **Kind:** design
- **Status:** open
- **Blocks:** implementation of the settled I15 guard policy
- **Rules:** `contracts.final`, `contracts.final.pending`, `runtime.borrows`

## Scope

[I15](dynamic-borrow-guards.md) closes the first-version design. Complete and
validate its library contracts and compiler translation before claiming support.
This work adds no new shared-invariant opening or direct final!(guard) semantics.

## Contract and lowering gates

1. Register the specific standard Ref/RefMut snapshot designations and payload
   Model forwarding, with conditional observation bounds, footprint/readability
   metadata and no T: 'static leakage. Runtime guards remain usable for any T.
   This is proposed designated support, not user implementation of Snapshot or
   an exception for all Deref types. Reconcile the snapshot RFC/spec and trust
   accounting before activating the library support.
2. State try_borrow/try_borrow_mut success/failure contracts, live guard authority,
   and the exact Deref/DerefMut entry/final relationships. Capture executes no
   runtime method; executable dereference has its ordinary runtime effects.
3. Translate implicit assignment reborrows and explicit named reborrows through
   rustc's real endpoints. Preserve reference replacement, descendants, cleanup
   and proof-only final terms. Do not capture a guard while its access is suspended.
4. State guard cleanup/forget contracts, get_mut and into_inner without inventing
   payload information from Unit. No special non-return guarantee is inferred
   from a normal-return contract; future no-panic evidence has its own issue.

## Bounded spike and acceptance workload

An isolated Rust probe plus annotated Locus workload is sufficient before
implementation; another broad stdlib study is unnecessary. Rust tests establish
runtime/borrow behavior only. The Locus checks remain pending until the compiler
can test them.

- Shared Ref captures remain equal under StableSnapshot; a conflicting mutable
  borrow attempt fails. Unsupported/unstable observations are not given that law.
- Simple `*guard = value` has a normal-completion equation to a saved pre-move
  observation, including non-Copy T. A panicking old-value destructor produces
  no normal-completion certificate and must not expose an invalid payload.
- A named reborrow ends, then the guard mutates again. The earlier final value
  must not become the guard's eventual final/release value.
- Capturing through an arbitrary user Deref is rejected; materializing a runtime
  reference then capturing it is a separate, ordinary operation.
- Successful/failing/reentrant attempts; drop, unwind and forgotten read/write
  guards. A forgotten borrow does not release its flag. get_mut/into_inner still
  follow their exclusive native access rules, without reviving old facts.
- Move a guard into a wrapper whose destructor mutates through it before field
  cleanup releases it. Standard guard Drop preserving the payload does not make
  the wrapper's complete cleanup inert; retain only justified frame facts.
- Negative cases for direct final!(guard), capture while a conflicting reborrow
  lives, stale facts across an intervening write, and Cell snapshots exposing T.
- Short-lived payloads and types with no Model/Snapshot still support runtime
  acquisition/destruction. Conditional observation facts cannot justify native
  requirements in the weaker checking context.

Later library coverage: Ref::map, RefMut::map, map_split and any related adapters.
Preserve the actual operation's failure/callback behavior and disjointness
contracts; connect splitting to [loan composition](resource-loan-composition.md).
Broader shared invariants belong to [I16](shared-lock-invariants.md).

## Log

### 2026-11-29, follow-up retained when closing I15

The owner and review converged on designated observations and ordinary
reborrow contracts. Separate validation from the settled architectural decision
so that closure does not imply a checked guard implementation or active trust.
No new spike has been run for this follow-up yet.
