# Resolving remaining iterator access and composing adapters

- **Kind:** decision
- **Status:** closed
- **Closed by:** the owner
- **Blocks:** grouped mutable iterator contracts, early exit and full traversal proofs
- **Rules:** `contracts.final`, `contracts.final.pending`, `runtime.borrows`, `runtime.loops`

## Adopted policy and remaining validation

The owner chose concrete slice IterMut and supported adapters first, using
ordinary contracts and framing at actual loan endpoints. The
[canonical policy](../design/grouped-mutable-loans.md#adopted-framing-and-cleanup-policy)
records the reviewed qualifications. This closes the policy choice, not the
compiler translation, library proofs or coordinated specification migration.

Retain exactly the content facts justified by applicable operation contracts
and framing. An unspecified possible mutation loses affected current-content
facts, not necessarily facts about separated regions. A weak contract gives
only its stated guarantee, not exact contents. Persistent observations retain
their StableSnapshot premise. Base shape/validity guarantees are scoped to a
slice iterator borrowing a still-live parent within its established access
boundary; they are not universal guarantees for arbitrary owning iterators.

Rustc supplies ownership, borrow and drop-use information. Locus must translate
it to logical loan identities and endpoints through moves, reborrows, transfers,
cleanup and unwind. A last textual use is insufficient. Inert cleanup does not
itself establish resolution or end outstanding yielded references.

Use rustc-established inert cleanup under the item's declared bounds, including
generic types such as Holder<'a,T> containing only IterMut<'a,T>. Unknown T does
not automatically imply effectful cleanup, and later monomorphization adds no
facts. A conservative may-drop result requires applicable cleanup contracts or
forgetting affected content facts. No custom Drop on the outer wrapper does not
mean its fields have inert cleanup. An ordinary Boolean or forgeable marker is
not evidence for this compiler property.

Inert cleanup contributes no runtime mutation; it does not preserve ownership
of consumed permissions, recover previously lost facts, or end access retained
elsewhere. Forget runs neither the wrapper's nor its fields' destructors, but
preserves only knowledge still held before it. Yielded references are framed
only when outside the operation's reach. Normal-return contracts cannot justify
facts on unwind paths; cleanup effects must still be accounted for.

Adapter certificates compose their actual delegated operations and overrides.
Skip<slice::IterMut> can preserve skipped elements; Skip over an iterator that
modifies before yielding cannot. Zip distinguishes child consumption from pairs
delivered. A general user-defined carrier/traversal protocol remains a follow-up.

The existing [loan-composition issue](resource-loan-composition.md) retains the
exact certificate generation, source elaboration, physical correspondence and
acceptance workload, including the open carrier-destructor fixture. No new
active trust entry or decided example is introduced by closing this issue.
The next discussion is [I14 interior-state capabilities](interior-state-capabilities.md).

## Original question

How does the checker establish that a remaining iterator loan has ended, expose
the corresponding proof-only final/current equation, and preserve outstanding
yielded loans through moves, adapters and cleanup?

The [grouped-loan design](../design/grouped-mutable-loans.md) puts concrete slice
IterMut before independent permission splitting. The supplied review suggests
static resolution at last use. That must mean an established end of access,
including implicit Drop and unwind uses, not the last textual read of a local.

## Original constraints and options

- Keep current/final equations inside proofs. They are not computational access
  to future values, ordinary ghost storage or a global content oracle.
- Follow moves into/out of containers, reborrows, aliases and transferred
  remainder slices. A final observation belongs to the original loan endpoint.
- A custom destructor may use the remaining iterator. Resolve only after the
  relevant access actually ends; a normal-return contract proves no exceptional
  postcondition. If cleanup effects are unknown, do not infer an exact unchanged
  remainder. Divergence gives no endpoint to assert was reached.
- Direct mem::forget of slice IterMut needs no destructor. It can abandon its
  remaining access without ending yielded references. Do not generalize that
  statement to forgetting a handle whose aliases still retain access.
- Choose the compiler certificate/loan-end rule, and the admissible library
  interface for describing traversal/resolution. A user-written Boolean method
  or marker trait must not authorize arbitrary future/current equalities.
- Options are an initial concrete-iterator rule with checked designated
  contracts, or a general verified carrier/traversal interface with explicit
  coherence obligations. Both must describe checking/runtime/export agreement;
  neither may use lexical last use as a shortcut.

## Acceptance workload

- Early loop exit, drop/forget with an outstanding yielded reference, and
  into_slice transferring the never-yielded remainder.
- next and next_back together; enumerate lifting the underlying relation.
- Moving the iterator to another local/container and resolving the right owner.
- [A container destructor using the remainder](../litmus/resources/iterator-resolution-drop.open.lc).
- [An inner split followed by a later outer write](../litmus/resources/nested-loan-endpoints.open.lc),
  linked primarily to the fixed-group decision.
- zip over disjoint slices of different lengths, recording child consumption
  separately from pairs delivered; full functional proof in the annotation
  milestone.
- Reject premature final-value evidence and ordinary data containing pending
  finals. Unknown adapters cannot inherit the concrete slice iterator's facts.
- A wrapper without a custom Drop whose field destructor mutates the remainder.
- A wrapper owning both the iterator and a yielded reference, with cleanup
  writing through both; yielded status alone must not imply separation.
- Skip<slice::IterMut> versus skip over a mutating underlying iterator, including
  delegated nth/advancement overrides and any relevant discarded-item cleanup.
- A generic Holder<'a,T> containing only IterMut<'a,T>, with inert cleanup
  established under generic bounds rather than at monomorphization.
- Forgetting a wrapper with Drop preserves only preexisting knowledge; dropping
  a no-drop-glue permission does not retain authority or resolve unrelated loans.
- A weak effect contract retains its relation rather than exact contents;
  uncontracted mutation invalidates only the conservatively reachable regions.

These are open Locus checking targets, not new trusted contracts or claims of
compiler acceptance. Preserve the existing acquisition/caller-unwind split.

## Log

### 2026-11-29, review of grouped loans and mutable iteration

The review supplied by the owner proposes static remaining-access resolution
and adapter contracts, with enumerate before zip. Record the agreed direction
and the stronger access-end criterion. A carrier destructor can still mutate
its iterator's remaining region after the last explicit source use; exact
resolution and certificate generation therefore remain open.

### 2026-11-29, Rust boundary controls

The [isolated controls](../spikes/grouped-loans/README.md) compiled with
rustc 1.100.0 (0ef1bc386 2026-11-09), edition 2024, and passed 9 tests. They
exercise nested endpoints; normal and unwind carrier destruction; yielded
references surviving drop/forget; remainder transfer; both iterator ends;
enumerate early exit; and unequal-length zip. Source and reproduction commands
are included. These are Rust behavior checks only, not Locus acceptance or a
proof of the resolution protocol. The two new .open fixtures remain open.

### 2026-11-29, owner adopts framing and inert-cleanup policy

After the contract/frame, generic cleanup and ownership qualifications, the
owner said:

> Good - mark it done and go to the next issue while pushing in background

Close the policy decision and update RFC 0009's linked record. Keep exact
translation from rustc facts to logical endpoints, library certificates and
uncompiled acceptance cases in resource-loan-composition. The next discussion
is I14: persistent interior-state observations through authenticated capabilities.
