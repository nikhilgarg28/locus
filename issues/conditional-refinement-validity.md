# Conditional trait evidence and native validity

- **Kind:** decision
- **Status:** open
- **Blocks:** generic method refinements and native-shaped verified Hash/Hasher
- **Rules:** `traits.impls.conform`, `traits.evidence`, `traits.bounds`, `export.traits`, `contracts.invariants.observed`, `runtime.loops`

## Question

May one native implementation expose additional contracts under stronger
logical/refinement bounds, both on methods and on implementation parameters,
when native validity is checked under the original weaker assumptions?

The proposed rule supplies one runtime body and separate evidence conditions.
Each exposed ancestor's guarantees are checked under its own assumptions.
Conditional evidence cannot alone justify a runtime precondition, sealed
construction, resource obligation or proof-dependent unreachable path.

## Options

1. Begin with independent native-validity checking and refined result proofs.
   Keep extra evidence out of runtime obligations; retain unconditional helper
   contracts in the native context. Restrict refinement-only proof annotations
   to meta results initially.
2. Add explicitly view-specific loop invariants and other proof annotations as
   part of the initial rule, with initialization/preservation/exit checks in
   the refined context. The native context must still justify its own body.
3. Retain the current narrower conditional-derive treatment and defer general
   handwritten implementations and generic method bounds.

The [conditional-refinement spike](../spikes/conditional-refinement/README.md)
supports the Rust shapes for option 1. Its hand-written formulas illustrate
option 2; their routing and premise reuse do not test a verification algorithm.
Public Rust marker traits are forgeable; actual checked evidence registration
remains necessary.

## Related gates

- The initial lowering candidate compares resolved runtime callees and rejects
  mismatches, asking for source qualification. Automatic pinning requires a
  separate resolve-and-rewrite stage. Logical stubs should have no receivers.
- The tested `BuildHasher<Hasher: HasherEvidence>` supertrait form propagates
  evidence without repeated where clauses; other associated-bound shapes
  remain to be validated.
- State simulation replaces exact-emission guarantees only if the owner adopts
  that change to I04; native interfaces and generic Hasher bounds are preserved.
- Existing invariant rules cover observable values after unwind. A verified
  catch contract and native-adapter unwind correspondence remain to be specified.
- Automatic classification of proof annotations by inferred requirements is
  an option to investigate, not an adopted rule.

## Log

### 2026-11-28, conditional-refinement spike

The owner asked: "Claude' response. I think you should take this into account
and do a spike to verify any assumptions etc."

The experiment tests native/refined Rust shapes, call-target divergence,
explicit proof contexts, conditional implementation evidence, defaults and
failure cases. Results and candidate future Locus source are linked above.
No semantic option is closed by the experiment.

### 2026-11-28, Claude review corrections

Reproduced the associated-supertrait encoding and logical-stub receiver hazard.
The spike now uses unqualified calls for its native/refined body comparisons,
and recommends compare-and-reject before any staged automatic pinning.
The candidate rejection sources were corrected from strongly bounded free
functions to refined methods with real weaker native views. The report now
separates Rust evidence and the event-order countermodel from illustrative
formula queries and an explicitly encoded context-routing policy. No option
above is adopted by these corrections.
