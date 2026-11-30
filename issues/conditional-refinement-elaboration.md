# Source elaboration for conditional proof annotations

- **Kind:** decision
- **Status:** open
- **Blocks:** precise source specification and decided conditional-annotation examples
- **Rules:** `runtime.loops`, `runtime.proofs.assigned`, `traits.evidence`, `traits.bounds`

## Settled policy and remaining source choices

The owner closed [context selection](conditional-refinement-annotation-selection.md).
Do not reopen dependency-based inference, the native default, no proof-search
fallback, the fixed context of mutable proofs or the native-validity boundary.
Implementation and proof workloads remain in
[conditional-refinement-annotations](conditional-refinement-annotations.md).

The preferred marker is illustrated as #[in_view(S: SmallSource)]. Settle its
exact where-predicate grammar and supported placement on logical/proof bindings
and annotations, including associated bounds, before making that illustrative
spelling normative. A marker names an existing offered checking context rather
than declaring one, testing a runtime condition or combining independent
certificates. No separately named view declaration is required.

Specify source elaboration of conditional call entries and implicit captures
when native typing alone cannot resolve the logical type. Choose dependency
collection or candidate-context elaboration, preserving resolved runtime call
identity and selecting a context before proof search. Ambiguity diagnostics
must name the incompatible contexts and required qualification. Source choices
must not silently weaken an annotation, discard an effectful call or infer a
new native precondition.

## Acceptance boundary

The [iterative linked-list example](../litmus/conditional-refinement/linked-list-hash.open.lc)
keeps its source question open here after closure of the selection policy.
Its comments still stand for the actual annotated loop to be written with the
settled grammar; neither compiler acceptance nor checked traversal lemmas are
claimed. Update the historical hashing/snapshot vocabulary consistently with
the adopted refinements and model capture when deciding the example.

Cover the full ordered workload in the implementation issue: named evidence,
concrete Vec::IntoIter extension with an established iterator contract,
iterative hashing, then generic extension with iterator specifications. Native
runtime calls and sealed constructions cannot rely solely on conditional facts.

## Log

### 2026-11-29, retain source choices when closing selection

The owner said:

> Good - please mark this issue closed and go to the next issue

Close the selection-policy issue as requested. Preserve exact marker grammar
and context-aware source elaboration separately, with the still-open hashing
fixture linked here. This records an existing remaining gate, not a new choice
between inference and explicit marking or a claim that implementation is done.
