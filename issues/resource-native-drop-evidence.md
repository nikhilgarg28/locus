# Native destruction without a Snapshot bound on the owner

- **Kind:** decision
- **Status:** open
- **Blocks:** verified generic Drop for permission-backed owners that admit all Rust element types

## Question

How can a native owner remain nameable and droppable for every Rust `T`, while
its content observations need `T: Snapshot`? The
[destructor spike](../spikes/destructor-cleanup/REPORT.md) exposes two gates:

1. Rust rejects `impl<T: Snapshot> Drop for Owner<T>` when `Owner<T>` itself
   has no such bound (E0367). An unconditional runtime Drop plus a conditional
   companion certificate compiles, but that tests only the evidence's type shape.
2. The approved [native-validity rule](../design/meta-results-and-refinement.md#conditional-evidence-and-native-validity)
   forbids conditional evidence from discharging resource preconditions in the
   native body. A destruction contract requiring Snapshot cannot be called there
   merely by moving that bound into conditional certification.

This combines with conditional logical storage and the proof fields of the
owner. It is not resolved by the successful executable Rust cleanup tests.

## Options

- Separate allocation ownership and initialization authority from observations
  of the values stored. Destruction uses an unconditional base contract; stronger
  Snapshot bounds expose content certificates. This is the recommended direction
  to investigate, with no new struct bound and no relaxation of native validity.
- Require Snapshot on the owner and its Drop implementation. This excludes some
  native Rust element types and reverses the existing container-bound direction.
- Initially trust a complete native owner-destruction adapter for all T and
  attach conditional content certificates. This is a larger trusted bridge than
  verifying the owner's destruction from small explicit primitives.

The [shape/content follow-up](../spikes/destructor-cleanup/SHAPE-CONTENT.md)
rewrites the candidate base signatures and owner's proof fields without a
Snapshot bound. Conditional content is offered first for StableSnapshot through
Maybe-valued historical observations and a readiness certificate. See
[resource-stamped-contents](resource-stamped-contents.md) for its correspondence,
future-value and observer obligations. The generic global content lookup is now refuted by a higher-order diagonal;
the unconditional shape split survives, but its content representation must be
reworked. The native Rust owner works for closures,
foreign values and a zero-length buffer of an empty type; no Locus proof of its
base invariants has been checked.

The source spelling and the adequacy of the first option remain open. Merely
using a symbolic snapshot carrier is not a proof of native resource validity.

## Acceptance evidence

- The same native owner stores and drops a closure or foreign type with no
  Snapshot implementation, without adding a bound to its runtime declaration.
- Its destruction proves physical ownership/initialization obligations under
  those native assumptions. No conditional fact rescues that proof.
- When T has Snapshot, content-level contracts remain available for that same
  runtime implementation.
- The typing skeleton and final Rust agree on Drop selection and drop checking.

The candidate workload is
[owners.lc](../spikes/destructor-cleanup/locus/src/owners.lc); the executable
encoding tests include the failing extra-bound impl and passing companion shell.

## Log

### 2026-11-29, owner-authorized destructor spike

The owner asked:

> Okay go ahead with the spike

Rust reproduced E0367. Reading the native-validity decision showed the second,
semantic gate. No new capture bound or exception to native validity is adopted.

### 2026-11-29, PR 31 shape/content follow-up

The owner authorized extending the spike after review of the stamped proposal.
The candidate owner now has unconditional shape/authority proof fields and Drop.
A conditional observer derives elements from recorded stamps instead of storing
a second contents sequence. The Rust encoding and tests support that separation;
physical correspondence, descriptor capture and Locus checking remain open.
Persistent content evidence currently requires StableSnapshot, which is stronger
than the Snapshot-only acceptance target above; call-local observations remain
a possible later extension rather than silently claiming that target is met.

### 2026-11-29, generic historical-content counterexample

During the same spike, a stable logical-function payload defeats the global
stored/recording proposal: it yields d(k)=d(k)+1. Thus the candidate observer is
not a general solution even though the base signature no longer requires
Snapshot. resource-stamped-contents records the counterexample and alternatives.
