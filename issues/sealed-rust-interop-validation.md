# Validate sealed proof-bearing values through ordinary Rust

- **Kind:** design
- **Status:** closed
- **Closed by:** the owner, recorded in PR #35
- **Blocks:** I20 separate-compilation and native-container interop validation
- **Rules:** `logic.boundary.logical-data`, `logic.boundary.plain-data`, `logic.unsafe.invariant`, `export.invariants-closed`

## Policy settled; mechanical checks carried to I21

The owner accepted the spike and locked I20's existing sealed-value policy.
No additional export mechanism or repeat Rust-only policy spike is required.
The remaining acceptance work below is carried to
[I21 mechanical validation](mechanical-locus-validation.md), not claimed complete
by closing this discussion. No Locus compiler/exporter or proof kernel checked
the workload.

Sealed values retain their own certified invariants when ordinary Rust stores,
moves or returns them through an eligible interface. This is already specified,
not a proposal to grant Rust code proof construction or to verify the native
algorithm it runs. Uncontracted mutation can lose value/history facts while
still returning a valid sealed value. Follow the conservative export rules in
the meta-result/refinement design; required proof inputs are not silently erased
to expose an otherwise invalid native interface.

## Completed Rust spike; Locus validation remains

The owner authorized the separate-crate experiment. The
[report](../spikes/sealed-interop/REPORT.md) records 19 Rust runtime tests in
debug and optimized builds and seven compiler rejections. Three independently
compiled libraries and a downstream test crate exercise exports, storage,
callbacks, associated types, guards, replacement and a thread handoff. Six
counterexample tests demonstrate insufficient export shapes and the existing
unsafe-invariant boundary. No Locus proof or export generation was checked.

The [future three-crate workload](../studies/sealed-interop/README.md) retains
the intended Locus clients and negative cases. No new semantic mechanism is
indicated by the Rust experiment; retain the policy and complete the real
frontend/export/kernel checks under I21. Do not repeat privacy-only probes as
a substitute for that validation.

## Acceptance work carried to I21

Start with one sealed Small whose private numeric field is below 100, and an
eligible public accessor carrying that result fact. Test separate crates:
Locus exports the sealed type and native interface; ordinary Rust uses generic
storage/iterators and returns a value; Locus recovers its invariant. Compare an
uncontracted replacement with a different valid Small: the bound survives,
but no equality with the original value follows.

Include native Vec/Option, Cell with a justified Copy implementation, guard
reads through RefCell/Mutex, and callbacks whose signatures and captures meet
the existing boundary rules. Distinguish Rust invoking an eligible verified
callback from Locus obtaining a traversal/effect contract for the entire Rust
iterator. Include mutable handoffs, associated types and generic boundary
metadata so separate compilation cannot hide exposed logical data.

Negative controls cover public mutation of invariant-dependent fields,
fabricating a sealed value without its constructor, exposed tuples containing
proofs, proof-dependent callback inputs, unsupported foreign ABI crossings and
reuse of pre-mutation facts after an uncontracted native operation. Preserve the
existing restricted shared-loan exceptions rather than rejecting every mention
of exposed logical data without context.

## Evidence limits and relationship to I21

A Rust export mirror can validate privacy, trait bounds, ownership, ABI shape
and separate compilation. It cannot establish Locus proof erasure, boundary
analysis or proof recovery. Those require the real lowering/checker and remain
I21 work. Existing stdlib/interior-state spikes supply examples to consolidate;
another runtime-only success is not proof that I20 is mechanically complete.
The owner authorized the Rust spike and matching workloads, not a new compiler
implementation or change to the existing export rules.

## Log

### 2026-11-30, I20 follows capacity and automatic-model decisions

The owner requested moving to the next issue after recording automatic Model
generation with explicit derive/impl precedence. Preserved I20's original scope
from the standard-library ledger: validate already-specified sealed-value Rust
interop, native iterators/containers, closure boundaries and guard reads. No
new export permission or active trust entry is proposed.

### 2026-11-30, owner requests the separate-crate spike

The owner said:

> So you want to do a spike here just to confirm? If so, go for it

Completed the independent Rust export mirror, downstream compiler probes and
future Locus workload. Results support the existing boundary: validity follows
sealed types, while uncontracted mutation/callback intermediaries do not supply
historical or result relationships. Bad exports and a native derive show where
Locus checking is needed beyond rustc; unsafe construction exercises the already
recorded assumption. Keep actual proof recovery and export metadata validation
open; this is not mechanically checked Locus interop.

### 2026-11-30, owner locks I20 and moves to I21

The owner said:

> Good - let's consider it locked and go to the next issue

Closed the I20 policy discussion after the separate-crate spike. Retain the
current sealed boundary, conservative export restrictions, callback-contract
distinction and unsafe-invariant assumption. Moved the actual Locus compiler,
export/import and proof-recovery obligations to mechanical-locus-validation;
the acceptance list above remains its concrete workload. Closure is not a claim
that a Rust mirror verified Locus semantics. No decided litmus or trust changes.
