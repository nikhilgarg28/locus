# Conditional refinement workload

Candidate Locus sources for the native/refined contract-view experiment. This
is an unverified future crate, not normative litmus. The proposed conditional
bound and meta-result syntax is not implemented. `cargo build` cannot compile
this crate yet. No source here depends on executable spike code.

- `src/relay.lc`: native and certified callers of a generic trait method.
- `src/hashing.lc`: logical state, method effects, and a native-shaped key body.
- `src/rejections.lc`: intended rejected examples; kept outside the library's
  module tree so the eventual accepted workload can be compiled independently.
  The bad bodies are refined methods with weaker native views. A strongly
  bounded free function and a runtime guard are positive contrasts.
- `src/loops.open.lc`: the missing invariant and a future annotation candidate;
  no new annotation spelling is adopted.

The owner subsequently selected the first conditional-evidence milestone.
Conditional facts may support refined results anonymously; explicit bindings
unavailable in the native view and refined-only internal annotations await the
[required follow-up](../../issues/conditional-refinement-annotations.md).
Its [open linked-list example](../../litmus/conditional-refinement/linked-list-hash.open.lc)
includes the actual traversal. The slice sketch here remains illustrative;
its free-function bounds are not automatically weakened to native bounds.

The independent [Rust/SMT spike](../../spikes/conditional-refinement/README.md)
tests proposed lowering shapes and explicit formulas. It does not compile or
verify these sources. The HashEvent/Seq support, Snapshot derivation, actual
proof terms, evidence registration, and whole-program source translation remain
required before this can be a verified library.
