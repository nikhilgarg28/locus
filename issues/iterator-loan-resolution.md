# Resolving remaining iterator access and composing adapters

- **Kind:** decision
- **Status:** open
- **Blocks:** grouped mutable iterator contracts, early exit and full traversal proofs
- **Rules:** `contracts.final`, `contracts.final.pending`, `runtime.borrows`, `runtime.loops`

## Question

How does the checker establish that a remaining iterator loan has ended, expose
the corresponding proof-only final/current equation, and preserve outstanding
yielded loans through moves, adapters and cleanup?

The [grouped-loan design](../design/grouped-mutable-loans.md) puts concrete slice
IterMut before independent permission splitting. The supplied review suggests
static resolution at last use. That must mean an established end of access,
including implicit Drop and unwind uses, not the last textual read of a local.

## Constraints and options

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
