# I20 separate-crate sealed-value workload

Three future crates describe the intended boundary: provider is Locus, native
is ordinary Rust, and client is Locus again. They have independent manifests
with path dependencies, not a dependency on spike code. A future export/import
driver must build the provider's Rust projection for native and retain Locus
metadata for client. These manifests describe that dependency graph; ordinary
Cargo cannot compile the .lc roots or perform that driver workflow today.

The sources use the owner-approved model-default and meta-result design. They
are candidate workloads, not decided litmus or checked proofs. Every `_` is an
obligation for the future checker. The unsafe/native boundary must not gain
algorithmic facts just because this workload's native source is visible.

- provider/src/lib.lc: sealed values, checked construction, output-only meta
  contracts and a proof-input constructor restricted to Locus.
- native/src/lib.rs: independently compiled generic storage/callback operations;
  it knows only ordinary Rust signatures.
- client/src/lib.lc: invariant recovery after mutable replacement, iteration,
  Cell/RefCell/Mutex and associated-type handoffs.
- cases/: negative boundary/proof workloads; none has been compiled as Locus.
- PROGRAMS.md: the full annotated sources in one reading packet.

The independent [Rust mirror](../../spikes/sealed-interop/REPORT.md) is evidence
for separate compilation and runtime/export shape only. It does not generate
the projection of these files or verify any proof. Use
`python3 studies/check_layout.py` to check paths and module wiring only.

Remaining gates: actual export/import metadata, proof recovery from sealed
types, companion contracts after erasure, associated-type exposure analysis,
callback projection/capture rules, checked derives and invariant provenance.
Guard and native-storage support retain their existing library dependencies.
