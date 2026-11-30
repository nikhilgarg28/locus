# Composing final states from several returned mutable loans

- **Kind:** decision
- **Status:** open
- **Blocks:** certified disjoint mutable access to permission-backed collections
- **Rules:** `contracts.final`, `contracts.final.pending`, `contracts.invariants.acquisition`

## Question

**Remaining contract and elaboration work, after adopting scoped edit!.** An edit! region
finishes its field loans before restoring the owner. This question is different:
returning several loans for the caller to use after acquisition has returned.

Can one named acquisition return multiple disjoint loans and one restoration
relation under the existing invariant rule? How does lowering bind every final
value to its original loan and handle reborrows ending at different points?

## Reviewed sequence and alternatives

[RFC 0009](../design/rfcs/0009-permissions-and-resources.md) and the
[grouped-loan record](../design/grouped-mutable-loans.md) propose one parent
acquisition returning several initialized disjoint references. Prove affected
invariants immediately after acquisition for all allowed final states; retain
the parent suspension until all descendant access ends. One parent permission
remains lent, without exposing independently owned fragments. No pending final
value becomes ordinary ghost data. Base shape/authority remain unconditional;
persistent typed-content contracts require their observation bound.

1. Fixed groups: integer-index slice get_disjoint_mut and split_at_mut,
   split_first_mut, split_last_mut. Match actual Result/Option/panic behavior.
   Include nested splitting followed by later writes to an intermediate half.
2. Growing groups: concrete slice IterMut, remaining-region transfer/resolution,
   next_back and enumerate. Yielded references can outlive the iterator.
3. Full functional traversal proofs, including enumerate and zip of disjoint
   slices, through the conditional-annotation milestone. Unequal-length zip
   distinguishes child consumption from pairs delivered.
4. Independent permission splitting and independently recoverable regions.

Exact group elaboration and contracts remain open here. The iterator's access-end
policy is now settled in [iterator-loan-resolution](iterator-loan-resolution.md).
Resolution must include implicit Drop and unwind uses, not just the last
explicit use of a source variable. Nothing here introduces runtime cleanup at
loan end, assumes a destructor runs after forget, or activates a trusted bridge.

This issue also retains the policy's implementation/validation gates: translating
rustc's facts into logical endpoints through carriers and cleanup; concrete
IterMut/adapter contract registration; compiler-established inert cleanup under
generic bounds; and the distinction between no runtime mutation and loss of
ownership of a consumed permission. Verify the complete acceptance checklist
in the closed policy record. The carrier-destructor open fixture links here
until its source contract, certificate generation and expectation are specified.

The alternatives are to keep single-element access for the first implementation,
or design a more general protocol for multiple independent acquisitions. The
latter must not quietly remove I01's one-acquisition-per-proof-field limit.

## Acceptance test

`litmus/resources/two-element-loans.open.lc`: a native vector with an
initialized-prefix invariant returns two disjoint elements. Mutate both, end
one early, reborrow the other, then recover the parent's shape and updated
contents. Include swapped reference variables and a sortedness invariant that
cannot be preserved for arbitrary writes. Caller panic must preserve existing
acquisition versus later-unwind behavior.

Add the [nested endpoint case](../litmus/resources/nested-loan-endpoints.open.lc),
N=0/1, error results, repeated/out-of-bounds indices and zero-sized elements.
The range form and HashMap need their own contracts: slice ranges require
non-overlap, while map lookups return optional references and panic if they
overlap. Map disjointness is selected-entry identity under the comparison and
borrow certificates, not raw query sameness.

## Log

### 2026-11-29, permission-core RFC drafting

Recorded as open, with a proposed relation and acceptance test. The owner has
adopted the token baseline, not a general simultaneous-loan rule.

### 2026-11-29, next discussion after edit! adoption

The owner adopted edit!, requested publication and asked to open the next issue.
Promote this existing open question to the current discussion. Start with one
acquisition returning two disjoint elements and one final-state relation; do
not assume independent acquisitions or arbitrary outstanding loans are adopted.

### 2026-11-29, converged sequence and iterator review

The owner supplied reviews agreeing with one grouped acquisition as the
foundation, existing slice APIs first, IterMut/enumerate next, full loop/zip
proofs after that, and independent permissions last. The latest review adds:

> The protocol must compose through iterator adapters.

Record that direction with the access-end qualification: container destructors
and transferred access prevent treating the last explicit use as resolution.
Keep exact rules and Locus acceptance open. The lifetime annotation alone does
not prove when resolution evidence becomes available.

### 2026-11-29, iterator policy closed; exact contracts retained

The owner adopted contract/frame-based preservation and the qualified inert-
cleanup criterion, requesting publication and the next issue. The policy record
closes; this existing issue keeps exact loan/certificate elaboration and the
uncompiled iterator acceptance cases. No general user-defined iterator protocol,
new trust, or premature final/current equation is introduced.
