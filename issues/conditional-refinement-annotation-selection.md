# Selecting the view of internal proof annotations

- **Kind:** decision
- **Status:** open
- **Blocks:** named conditional bindings and refinement-only loop invariants
- **Rules:** `runtime.loops`, `runtime.proofs.assigned`, `traits.evidence`, `traits.bounds`

## Question

How does an internal logical binding or annotation declare which verification
views may use it, when its types or evidence are unavailable under native
bounds? The first conditional-evidence milestone excludes such annotations;
the [required design follow-up](conditional-refinement-annotations.md) must
add them without letting their facts justify native runtime obligations.

## Options

1. Require explicit view marking for conditional bindings and annotations.
2. Classify them by well-formedness under the native and refined bounds, with
   explicit qualification for ambiguity.
3. Infer conditional meta bindings from the selected call contract, but require
   an explicit view for user-written loop and other internal annotations.

Evaluate diagnostics, dependent witnesses, assignment and branch joins, and
whether adding a bound unexpectedly changes an annotation's availability.
Classification must not be based on whichever proof search happens to succeed.

## Acceptance example

[Linked-list hashing](../litmus/conditional-refinement/linked-list-hash.open.lc)
records the real loop and the required refined invariant in comments. Decide
its syntax and elaboration, plus adversarial native-obligation cases, before
turning it into a decided example. Native-safe recursion or library wrappers
do not by themselves test the missing loop-annotation mechanism.

## Log

### 2026-11-28, owner approves the conditional-evidence milestone

Separated this remaining syntax/elaboration choice from the settled
native-validity rule and the open design milestone. The owner approved the
follow-up, not one of these annotation spellings or classification policies.
