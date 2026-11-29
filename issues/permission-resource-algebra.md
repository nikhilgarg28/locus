# Generic permission algebra and machine-bound resource authority

- **Kind:** decision
- **Status:** open
- **Blocks:** the permission-core RFC and reusable non-memory resource protocols

## Question

Can the permission core use a library `Resource` algebra with sealed non-Copy
ZST `Perm<R>` values? Which token operations are foundational, and how do they
separate abstract ghost state from authority over memory and external handles?

The [exploratory spike](../spikes/perm-resources/REPORT.md) supports the
representation but does not verify any Locus program or add accepted trust.
Its [Locus workload](../spikes/perm-resources/locus/src/lib.lc) records candidate
signatures and blocked steps. It excludes meta inputs and new permission sorts.

## Decisions still required

1. The Resource laws and total/partial join policy, including all invalid values.
2. Fresh instance identities, live holding identity, and permitted token creation.
3. Formalize the adopted shared result `valid(join(a,b)) || a === b`,
   alongside strong owned/exclusive validation. It does not count aliases twice.
4. Same-instance evidence for arena lookup. The weaker shared rule handles the
   bound without general separation evidence; full Locus validation is pending.
5. Frame-preserving updates and protected correspondence with real state.
   An exclusive `Closed -> Open` ghost update does not open a file.
6. Aggregate and heterogeneous resource descriptions, without runtime maps
   solely for proof bookkeeping.
7. Affine loss versus required completion, and the runtime owner's Drop policy.
8. Interaction with the existing loan, dismantling, conditional storage and
   shared-invariant gates in [permissioned-pointers](permissioned-pointers.md).
9. Resource-aware unsafe interoperability: decide the explicit global
   authenticity/non-duplication obligation for sealed runtime wrappers. Rust
   memory safety alone does not protect logical authority in a ZST. Options are
   to extend the unsafe-invariant assumption explicitly, or initially restrict
   such wrappers to controlled boundaries. Direct `Perm<R>` already retains the
   existing restrictions on exposed logical type arguments.

The adopted direction is now specified by proposed
[RFC 0009](../design/rfcs/0009-permissions-and-resources.md). Exact physical
bridges, multiple loans and dismantling have separate open decision issues.

## Options

- Keep concrete per-resource tokens and defer a generic algebra.
- Use a generic algebra with strong owned/exclusive and weaker disjunctive
  shared validation, as tested in the review follow-up.
- Add a general borrowed-separation mechanism with the generic algebra.

All options need explicit physical-operation contracts. No option gains safe
raw memory/IO access from a user-created abstract token alone.

## Log

### 2026-11-28, owner-authorized Perm<R> spike

The owner asked:

> Great - please do the spike and try to get answers for both the narrower case of permissioned pointer as well as broader resource abstraction.

The experiment compares intended Locus contracts, Rust checking encodings and
finite resource models. It does not close I09, choose a validation policy, or
change the accepted semantics. The report records which original questions
were exercised and which remain open.

### 2026-11-29, Claude review and targeted validation

Claude proposed weakening shared validation to compatibility OR sameness of
descriptions. The [follow-up](../spikes/perm-resources/REVIEW_FOLLOWUP.md) checks
9,140 shared calls across six finite resource models. Different root/handle
descriptions recover the arena bound; the same-instance premise remains.
This is a supported candidate, not an owner decision or a kernel proof.

Claude also correctly identified that existing proof-field invariant rules
already reject the mutex example's intermediate mutation. External lock
invariants remain open; the proof-field case needs no new poison policy.

### 2026-11-29, owner adoption and permission-core RFC

After the recommendation to adopt the non-Copy ZST baseline, the disjunctive
shared validator, and the existing-invariant explanation of mutex recovery,
the owner replied:

> Yes sounds good - please continue

RFC 0009 records that subset and proposes the core contracts. Physical bridges,
multiple-loan restoration and owner dismantling remain explicit open decisions;
the issue is not closed and no active trust entry is changed. The draft also
identifies global resource authenticity as an unsafe-boundary obligation beyond
ordinary Rust memory safety.

### 2026-11-29, in-place operation and destruction experiment

The owner authorized [a focused spike](../spikes/destructor-cleanup/REPORT.md)
of update_in_place, split_off, join_into and derived abandonment, together with
destructor-local suspension and combined physical destruction. A finite model
checks in-place transitions; runtime ZST stubs check ownership encoding only.
The spike adds no accepted primitive or trust entry and leaves the owner choices
open. Destruction's native-validity dependency is tracked separately.
