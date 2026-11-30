# Selecting the view of internal proof annotations

- **Kind:** decision
- **Status:** closed
- **Closed by:** the owner
- **Blocks:** named conditional bindings and refinement-only loop invariants
- **Rules:** `runtime.loops`, `runtime.proofs.assigned`, `traits.evidence`, `traits.bounds`

## Decision and remaining work

The owner adopted dependency-based context selection, recorded in the
[canonical design](../design/meta-results-and-refinement.md#conditional-annotation-context-selection).
Call-supplied evidence inherits its selected contract's context. Authored
annotations use the least demanding available context supporting their resolved
type and initializer dependencies, including implicit captures and trait
evidence. With no conditional dependencies they default to native checking.
Proof search never selects a context or retries a failed proof in a stronger one.

An explicit bounds-based marker selects an existing context; it cannot invent
assumptions or automatically combine separately offered contexts. Ordinary
trait implication and normalization, not textual equality or logical proof
search, determine matching. Incomparable resolutions require qualification or
a marker. A dependency being available in multiple stronger contexts is not
itself ambiguity. A mutable proof variable's context is fixed at declaration;
an incompatible assignment suggests marking that declaration.

Every proof-dependent runtime operation must be justified in every context in
which it is exposed. A function that already requires the stronger bounds has
no invented weaker interface. Erased annotations never erase runtime effects
or affine permissions. Scope, value versions, pending-final restrictions and
checking every exposed ancestor under its own assumptions remain unchanged.

This closes the I10/I25 selection-policy decision, not its implementation.
[Annotation work](conditional-refinement-annotations.md) remains open, including
the context-aware elaborator and actual loop proofs. Exact source grammar and
remaining elaboration decisions are retained in
[conditional-refinement-elaboration](conditional-refinement-elaboration.md).
`#[in_view(S: SmallSource)]` is the preferred illustrative spelling, not a claim
that its grammar or lowering has been implemented. No spec rule, decided litmus
outcome or active trust entry changes here.

## Original question

How does an internal logical binding or annotation declare which verification
views may use it, when its types or evidence are unavailable under native
bounds? The first conditional-evidence milestone excludes such annotations;
the [required design follow-up](conditional-refinement-annotations.md) must
add them without letting their facts justify native runtime obligations.

## Original options

1. Require explicit view marking for conditional bindings and annotations.
2. Classify them by well-formedness under the native and refined bounds, with
   explicit qualification for ambiguity.
3. Infer conditional meta bindings from the selected call contract, but require
   an explicit view for user-written loop and other internal annotations.

The adopted rule combines inference from resolved dependencies with explicit
selection where needed. Its validation must cover dependent witnesses,
assignment, branch joins and changes to available bounds.

## Acceptance example

[Linked-list hashing](../litmus/conditional-refinement/linked-list-hash.open.lc)
records the real loop and the required refined invariant in comments. It now
links the remaining source/elaboration decision, not this closed selection
question. Native-safe recursion or library wrappers do not by themselves test
the loop-annotation mechanism. Named evidence, concrete Vec::IntoIter extension
and iterative hashing precede generic extend with iterator specifications.

## Log

### 2026-11-28, owner approves the conditional-evidence milestone

Separated this remaining syntax/elaboration choice from the settled
native-validity rule and the open design milestone. The owner approved the
follow-up, not one of these annotation spellings or classification policies.

### 2026-11-29, owner closes the reviewed context-selection decision

After the dependency-inference refinements and bounds-based marker review,
the owner said:

> Good - please mark this issue closed and go to the next issue

Record the selected policy and native-runtime boundary in the canonical note.
Keep implementation, exact source elaboration, iterator contracts and checked
loop workloads open. The next discussion returns to I09's actual iterator
access-end/resolution rule; this closure does not certify that protocol.
