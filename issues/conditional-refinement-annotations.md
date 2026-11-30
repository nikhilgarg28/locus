# Named conditional evidence and refinement-only annotations

- **Kind:** design
- **Status:** open
- **Blocks:** general verified collection hashing after the first conditional-evidence milestone
- **Rules:** `runtime.loops`, `runtime.proofs.assigned`, `traits.evidence`, `traits.bounds`, `contracts.invariants.observed`

## Scope

The owner approved the [native-validity rule and first milestone](../design/meta-results-and-refinement.md#conditional-evidence-and-native-validity).
The original first milestone allows anonymous conditional facts in refined
meta-result proofs, but not named conditional meta bindings or refinement-only
internal annotations. The owner subsequently added the narrow conditional
proof-field initialization/preservation direction in the
[content-fragment decision](resource-stamped-contents.md): pure erased field
initializers may use refined assumptions, and applicable object invariants are
preserved through every mutation path, even through a base interface. Exact
elaboration and checking remain to be implemented. This does not admit general
conditional local bindings or loop annotations. This issue is the required next
design milestone, not a later backlog item. It does not reopen native validity
or authorize new trust.

Support names for conditional proofs and logical witnesses, and internal proof
annotations including loop invariants, in their applicable verification view.
The native checking skeleton omits those unavailable entries without omitting
runtime effects. Conditional evidence must never justify a native precondition,
sealed construction, ownership obligation or proof-dependent runtime path.

## Settled selection and remaining work

- Implement the owner-adopted [annotation selection](conditional-refinement-annotation-selection.md):
  call evidence inherits its selected contract's context; authored annotations
  infer the least demanding context from resolved dependencies, defaulting to
  native when unrestricted. Explicit bounds-based markers select existing
  contexts. No proof-search selection, stronger-context retry, invented combined
  assumptions or retroactive reassignment of a mutable proof's context.
- Finish [source elaboration](conditional-refinement-elaboration.md), including
  marker grammar and cooperation between dependency collection and context-aware
  typing. A missing native Snapshot/Model bound must not prematurely reject an
  annotation that belongs to an offered refined context.
- Specify dependency and scope for named witnesses and proofs, assignment,
  branches, joins, reborrows and invalidation. Preserve unconditional meta
  bindings and facts shared with native checking.
- Check invariant initialization, preservation, `continue`, `break` and all
  normal exits in the applicable view. Every ancestor contract still has its
  own obligation under its own assumptions.
- Preserve native call identities and evaluation, including effectful calls
  that produce an erased proof. Specify the actual certificate/VC construction;
  manually routing formulas in a harness is not an implementation.

## Acceptance workload

Start with named conditional results and propagation through logical lemmas.
Reject using conditional evidence alone for a native proof-argument call such
as use_small(n,p), or a native sealed SmallNumber construction. Accept an
independently justified native call and a function whose own declared bounds
already provide the evidence. Test implicit model captures, associated bounds,
native default without proof-search fallback, explicit markers, incomparable
contexts, and fixed-context mutable proof variables with useful diagnostics.

Next verify extension from another Vec's IntoIter. Its actual next contract
must relate Some to the first remaining element and the advanced remainder,
and None to an empty remainder. Moving rather than cloning avoids an additional
clone-preservation premise. Do not assume iterator semantics from concreteness.

[Linked-list hashing](../litmus/conditional-refinement/linked-list-hash.open.lc)
must then verify the actual iterative non-contiguous traversal in Locus. Its
invariant relates the current state and remaining suffix to the entry state
and full trace.
Verify the loop and any traversal helpers; assuming a whole-traversal helper
contract is insufficient. Proved sequence/run lemmas are ordinary dependencies.
The example is open and uncompiled; it uses the proposed hashing vocabulary
without adopting that independent library contract choice.

After a refined iterator/traversal specification exists, check a generic
Buffer<T>::extend whose full contract states that final
contents equal the initial contents followed by all appended input observations.
Verify its actual loop, with the conditional relation across iterations, under
the content-observation bound while keeping its native obligations independent.
The iterator's produced sequence is part of that specification, not a fact that
an ordinary IntoIterator bound supplies. A recursive hashing implementation is
not a replacement for the iterative test of conditional loop annotations.
A loop that merely preserves owner validity by repeatedly calling certified
push does not inherently require a new conditional loop annotation; that weaker
claim must not be confused with the full traversal contract.

The [grouped-loan sequence](../design/grouped-mutable-loans.md) adds actual
mutable traversal: iter_mut().enumerate(), then zip of two iter_mut values over
disjoint slices. Under the appropriate observation bounds, prove the complete
content transformation with loop invariants over visited positions, remaining
regions and entry values. State wrapping arithmetic or prove range conditions.
Include early exit and unequal lengths for zip: each underlying iterator's
consumed items need not coincide with the pairs delivered by zip. Do not replace
the real loop with a trusted whole-traversal helper. The
[remaining-access resolution policy](iterator-loan-resolution.md) is settled,
but its [certificate implementation](resource-loan-composition.md) is a separate
dependency; loop annotations alone cannot manufacture it.

Include positive cases for named conditional proof and witness bindings,
unconditional helper facts, and all loop edges. Include negative cases where
a conditional binding or invariant is used to discharge a native obligation,
where an old-state fact is reused after invalidating mutation, and where only
the strongest contract is checked. Compare actual runtime resolutions too.

Do not claim general verified collection hashing until this workload is checked
with the required library proofs and the relevant hashing contracts settled.

## Log

### 2026-11-28, owner decision on PR #27

Created as the explicitly required follow-up to option 1. The owner approved
named conditional bindings and view-specific annotations as the next milestone,
with a linked-list traversal acceptance test. Syntax remains open. This issue
is scheduled by dependency, not assigned a calendar deadline.

### 2026-11-29, conditional fields and the extend acceptance target

The owner settled the reviewed content-fragment architecture and its narrow
conditional proof-field initialization/preservation extension. Preserve native
validity and check all relevant mutation paths, rather than only functions
declaring a refined result. Generic extend with a full content contract is an
additional acceptance target here; loop-based methods are not categorically
deferred when their only obligation is preservation through certified calls.

### 2026-11-29, mutable iterator and adapter acceptance targets

The reviewed grouped-loan sequence places IterMut/enumerate after fixed slice
groups and full loop/zip proofs in this annotation milestone. Add those targets
without dropping linked-list hashing or Buffer::extend. Named conditional
evidence, native validity and the proof-only future-value boundary still apply.

### 2026-11-29, owner closes selection policy; validation stays open

The owner asked to close the reviewed context-selection decision and move on.
Record the dependency-based policy and explicit bounds direction in the
canonical note. Keep this implementation/migration workload open and retain
exact source choices in conditional-refinement-elaboration. Order acceptance
as named evidence, concrete Vec::IntoIter extension, iterative linked-list hash,
then generic extend once iterator contracts exist. No Locus checking is claimed.
