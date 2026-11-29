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

## Chosen direction and remaining work

The owner approved the minimal base layer and explicit typed contents on
2026-11-29, recorded in [RFC 0009](../design/rfcs/0009-permissions-and-resources.md).
Base shape, identity/layout and authority need no observation bound or per-write
version stamps. Conditional content uses explicit frozen typed state, never a
universal name-to-value lookup. The RFC remains proposed; no trust is activated.

The [typed-content experiment](../spikes/typed-content/REPORT.md) checks an
unbounded native owner, deferred nominal storage and conditional normalization.
The first runtime acceptance criterion has experimental evidence. The second,
proving physical resource obligations in Locus under native assumptions, is not
closed by that evidence. Initially the bridge targets sized T/default allocation;
DSTs and custom allocators remain separate.

Still required: base descriptor capture, typed-state/physical correspondence,
conditional invariant and annotation elaboration, loan-end restoration and actual
Locus proof checking. Persistent content certificates initially require
StableSnapshot; Snapshot-only call-local observations remain a possible extension.

Earlier alternatives were a Snapshot bound on the owner, or a larger trusted
owner adapter. Neither is the chosen architecture. The attempted global stamped
lookup was refuted by a higher-order diagonal; its record remains in
[resource-stamped-contents](resource-stamped-contents.md).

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

### 2026-11-29, owner-approved minimal base and typed content

After the four qualifications about evidence, unnecessary version stamps,
expanded positivity and joint trust review, the owner said:

> Okay - sounds good and please proceed.

RFC 0009 records the chosen architecture. The new typed-content spike tests
conditional storage plus unconditional Drop and useful functions over earlier
frozen observations. This issue stays open for the unchecked native resource
proofs and lowering obligations; the architecture choice is not being reopened.
