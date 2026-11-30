# Conditional trait evidence and native validity

- **Kind:** decision
- **Status:** open
- **Blocks:** RFC/specification reconciliation of the owner-approved conditional-evidence rule
- **Rules:** `traits.impls.conform`, `traits.evidence`, `traits.bounds`, `export.traits`, `contracts.invariants.observed`, `runtime.loops`

## Owner decision recorded; RFC reconciliation pending

On 28 November 2026 the owner adopted option 1, explicitly covering both
method-level and implementation-level evidence, including hand-written
implementations. The permanent rule and the first-milestone restriction are
recorded in [the canonical design](../design/meta-results-and-refinement.md#conditional-evidence-and-native-validity).
The owner decision is settled; this record stays open pending its reconciliation
into the RFC/specification process, not another choice among the options below.

Conditional evidence cannot discharge native runtime obligations. Initially it
is available anonymously to refined result proofs, with no explicit bindings of
conditional meta entries and no refinement-only internal annotations. Ordinary
native facts and invariants are reusable in the refined context at matching
program points under existing scope, version and frame rules.

The [required annotation follow-up](conditional-refinement-annotations.md) is
open implementation/design work, with a linked-list traversal acceptance test.
Its [annotation selection](conditional-refinement-annotation-selection.md) is
now settled; [exact source elaboration](conditional-refinement-elaboration.md)
and checked loop workloads remain open.

## Original question

May one native implementation expose additional contracts under stronger
logical/refinement bounds, both on methods and on implementation parameters,
when native validity is checked under the original weaker assumptions?

The proposed rule supplies one runtime body and separate evidence conditions.
Each exposed ancestor's guarantees are checked under its own assumptions.
Conditional evidence cannot alone justify a runtime precondition, sealed
construction, resource obligation or proof-dependent unreachable path.

## Options considered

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

### 2026-11-28, owner adopts option 1 on PR #27

After the proposal distinguished the permanent native-validity rule from the
first milestone, explicitly included hand-written conditional implementations,
restricted named conditional meta bindings initially, and required an open
linked-list hashing follow-up, the owner said:

> Go for it - please in background commit and update the PR. And go to the next issue

Recorded the decision in the canonical design and linked draft RFCs 0006 and
0007 to it. Created open design and annotation-selection records plus the open
linked-list example. No new annotation syntax, hashing trust, pointer policy or
decided litmus outcome is selected by this change. RFC acceptance and normative
reconciliation remain under the existing process.

### 2026-11-29, annotation selection settled

The owner closed the dependency-based selection-policy decision. Named call
evidence inherits its contract's context; authored annotations infer from
resolved dependencies with native as the default, or explicitly select an
existing context by its bounds. Native validity remains unchanged. Exact
source elaboration and implementation remain in the linked annotation work;
the first-milestone restriction above is retained as historical scope.
