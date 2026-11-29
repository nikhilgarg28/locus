# Composing final states from several returned mutable loans

- **Kind:** decision
- **Status:** open
- **Blocks:** certified disjoint mutable access to permission-backed collections
- **Rules:** `contracts.final`, `contracts.final.pending`, `contracts.invariants.acquisition`

## Question

**Current owner discussion, after adopting scoped edit!.** An edit! region
finishes its field loans before restoring the owner. This question is different:
returning several loans for the caller to use after acquisition has returned.

Can one named acquisition return multiple disjoint loans and one restoration
relation under the existing invariant rule? How does lowering bind every final
value to its original loan and handle reborrows ending at different points?

## Proposal and alternatives

[RFC 0009](../design/rfcs/0009-permissions-and-resources.md) proposes one parent
acquisition returning two initialized `&mut T` values. Its final contents are
the entry contents updated at two distinct indices. Prove all affected
invariants immediately after acquisition; retain the parent suspension until
every descendant loan ends. No pending final value becomes ordinary ghost data.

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

## Log

### 2026-11-29, permission-core RFC drafting

Recorded as open, with a proposed relation and acceptance test. The owner has
adopted the token baseline, not a general simultaneous-loan rule.

### 2026-11-29, next discussion after edit! adoption

The owner adopted edit!, requested publication and asked to open the next issue.
Promote this existing open question to the current discussion. Start with one
acquisition returning two disjoint elements and one final-state relation; do
not assume independent acquisitions or arbitrary outstanding loans are adopted.
