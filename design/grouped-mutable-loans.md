# Grouped mutable loans and iterator composition

**Reviewed direction, 29 November 2026; exact rules remain proposed.** This
develops RFC 0009 section 6. It records the converged sequence from the owner
discussion and supplied reviews, not completed Locus verification or a new
active trust entry. The decision and validation record is
[resource-loan-composition](../issues/resource-loan-composition.md).
The owner subsequently adopted the iterator framing/cleanup policy below;
its implementation and exact certificate validation remain open.

## One acquisition, several child loans

A parent lends one permission for a group of disjoint accesses. The first
interface exposes ordinary Rust references, not independently owned permission
fragments. Successful acquisition identifies each child loan and relates the
parent's eventual contents to those children's final observations and the
unaffected remainder.

For integer indices i[0..N], schematically:

```text
final_contents = entry_contents
    .update(i[0], final_element(loan[0]))
    ...
    .update(i[N-1], final_element(loan[N-1]))
```

This is a proposition about final values, not a sequence of pending values
stored as ordinary logical data. Prove the update/framing/commutation lemmas
from the sequence definition. Disjointness is about lent places and authority,
not inequality of machine addresses; zero-sized elements are a required case.

Where an owner invariant is suspended, prove it immediately after acquisition
for every final state the contract permits. The parent stays unavailable until
all descendant access ends. Reborrows and reference replacement follow the
existing identity rules; reassignment cannot retarget an earlier contract.
Initialization can survive arbitrary writes to initialized elements; sortedness
generally cannot. The primitive lends elements, not clearable optional slots.

The base contract works for every Rust T and governs shape and authority. Exact
persistent content observations initially require StableSnapshot. This changes
neither the base/content split nor the authenticated-correspondence obligation.
One whole parent capability remains lent; the exclusive content algebra is not
silently given independently splittable fragments. Acquisition unwinding uses
I01 only where I01 applies; ordinary slice operations do not gain abort guards
merely because they return several references.

## First milestone: existing slice interfaces

- Slice get_disjoint_mut with integer indices and fixed N, returning
  Result<[&mut T; N], GetDisjointMutError>. State both outcomes: success gives
  pairwise distinct in-bounds positions and framed updates; error returns no
  element loans and leaves the slice contents unchanged under the observation
  bound. Include N=0/1, duplicates and out-of-bounds indices.
- split_at_mut, split_first_mut and split_last_mut. Preserve the actual return
  shape, empty cases and panic behavior. Slice lengths stay fixed and final
  parent contents recombine from the child regions in their original order.
- Recursive splits, including later reuse of an intermediate parent. An inner
  split describes its own acquisition endpoint. If the caller mutates that half
  afterwards, its outer final value includes the later operation. Equal source
  variable names or lifetime parameters do not collapse those endpoints.

The generalized slice API also takes ranges. Those require the API's actual
overlap predicate, including empty-range conventions, rather than unequal
range values. HashMap::get_disjoint_mut returns [Option<&mut V>; N], missing
entries give None, and overlapping lookups panic. Map disjointness follows the
selected entry/equality/borrow policy, not query representation sameness. These
are follow-ups to the integer/split workload, not silently certified by it.

Shared output lifetimes already impose the parent restriction for these Rust
interfaces. Locus must still track loan identity and prove the content relation;
this is not supplied by rustc accepting the signature. Parallel callbacks such
as rayon::join additionally need their own concurrency/callback contracts.

## Second milestone: a growing group through slice IterMut

The iterator controls a remaining region. Each successful next transfers one
element to a child loan, records its original position, and links its entry and
final observations to the parent group. next_back does the same at the other
end. None records exhaustion for this specified iterator. Already yielded
references may coexist, outlive the iterator and have their own reborrows.

Remaining access has three possible dispositions:

1. Continue yielding disjoint elements.
2. Transfer the remainder, for example through into_slice. The returned slice
   then carries its own future-content relation; never-yielded elements may
   change through it.
3. End remaining access without transfer. Resolve that remaining loan using
   its actual state at its endpoint, leaving yielded loans unresolved.

This is a static logical step, not a runtime callback or a destructor obligation.
However, **a local's last explicit source use is not the criterion**. Moves,
stored carriers, aliases, reborrows, implicit destructor accesses and unwind
cleanup must be accounted for. A container destructor can drain its iterator
and mutate the elements after the container's last explicit use. A source move
does not end access; a runtime lifetime annotation does not execute a cleanup.

Directly forgetting a slice IterMut can end its remaining access without
running a destructor, while previously yielded references stay live. This must
be justified by its concrete ownership/escape semantics. Forgetting one handle
to a shared container does not resolve access retained by other aliases. A
leaked object's bytes may outlive its reference lifetime; the relevant property
is whether any permitted future access remains, not when the bytes disappear.

Ending the iterator object does not end its child loans. For example:

```rust
let mut it = xs.iter_mut();
let first = it.next().unwrap();
drop(it);
*first = 10; // The yielded reference remains usable.
```

Do not conclude at each next that the whole not-yet-yielded remainder is
unchanged forever. It may be yielded later or transferred to another API. The
traversal relation must retain the remaining region and compose each operation.
Unspecified operations must not inherit a preservation guarantee just because
their Rust type implements Iterator. This applies to adapter overrides too.

Acceptance targets: early exit; outstanding references after drop and forget;
into_slice; next_back interleaved with next; moving the iterator into a carrier;
a carrier destructor that mutates the remainder; and enumerate. Include a
negative attempt to derive a final value before the matching access ends, and
an attempt to store unresolved final observations as ordinary ghost data.

The access-end policy is recorded in the closed
[iterator-loan-resolution decision](../issues/iterator-loan-resolution.md).
Exact translation and certificate validation remain in
[resource-loan-composition](../issues/resource-loan-composition.md), not a
consequence of the word liveness or a user-forgeable Resolve law.

## Adopted framing and cleanup policy

**Owner decision, 29 November 2026.** Start with concrete slice IterMut and
supported library adapters. Require no new iterator-specific frame rule:
retain the content facts justified by applicable operation contracts and
ordinary framing at established endpoints. A possible mutation without a
sufficient effect contract loses affected current-content facts; it does not
automatically lose facts about separated regions. A contract giving only
nonnegative elements does not give their exact values. Persistent content
observations still require the chosen StableSnapshot bound.

Rustc supplies ownership, borrow and relevant drop-use facts. Locus translates
them into logical loan identities and endpoints, including moves, transferred
remainders, aliases, nested reborrows and cleanup paths. Framing establishes
that an operation did not change a region; resolution additionally establishes
that the relevant access has ended. Neither inert cleanup nor a lifetime name
alone establishes the latter. No pending final value becomes ordinary data.

For cleanup, use rustc's established type property under the declared generic
bounds: if dropping the value is known to do nothing, it contributes no runtime
mutation. This is the one-way fact underlying a false needs_drop result, not an
arbitrary Boolean or user marker. A conservative true/may-drop result is not
evidence of mutation; use applicable cleanup contracts or forget affected facts.
Unknown generic parameters do not force may-drop when inertness follows from
structure: a holder containing only slice IterMut<'a,T> does not drop a T.
Facts are not added by later monomorphization.

Account for all cleanup that may reach the region, including field destructors
when the outer type has no custom Drop. Inertness does not preserve ownership
of a consumed Perm, restore facts previously lost, or terminate yielded/aliased
access. Forget runs no wrapper or field destructors but has only that framing
effect on knowledge already available. A yielded reference is independently
framed only if the operation cannot reach it; a wrapper can own both it and the
remaining iterator and mutate both during cleanup.

| Case | Content knowledge retained |
|---|---|
| Direct slice IterMut drop/forget | Previously known remainder contents survive the inert operation; yielded loans keep their endpoints. |
| Transparent wrapper cleanup | Preserve facts if every cleanup operation reaching the region is inert or has a sufficient contract. |
| Specified operation or destructor | Retain its applicable contract and frame consequences, not automatically exact contents. |
| Unspecified possible mutation | Forget affected current contents; frame other regions only with established separation. |
| into_slice | Transfer remaining access to the returned slice; do not resolve it prematurely. |
| Skip<slice::IterMut> | Skipped elements remain unchanged under this concrete iterator's advancement contracts. |
| Generic adapters | Compose actual underlying operations, overrides and relevant cleanup; mutating-before-yield means skipped elements can change. |

Length, allocation and initializedness facts are retained only within the
established access boundary of a slice borrowing a live parent. This is not a
claim that an owning iterator preserves an allocation it destroys. On unwind,
normal-return certificates are unavailable and cleanup effects still count;
retain only independently justified base, validity and frame facts. A destroyed
owner supplies no live allocation. No new exceptional contract is inferred.

The adapter library must cover actual delegation such as next/nth/advancement
overrides, not an assumed implementation by repeated next. A future general
carrier protocol can use these same framing principles with its own checked
contracts; no arbitrary Iterator implementation is certified by this decision.

Additional acceptance targets are a mutating field destructor inside a wrapper
without custom Drop; one wrapper mutating both remaining and yielded access;
skip over a mutating iterator; a generic inert IterMut holder; consumed no-drop
permissions losing authority; and weak contracts preserving only their stated
relations. These are required tests, not newly run experiments.

## Adapters and full traversal proofs

Specify a traversal relation and prove its composition laws. Each supported
adapter must account for its underlying iterator, produced items, remaining
access and final-state relationships. enumerate preserves the underlying loan
identities and adds positions. Start with it in milestone two.

Milestone three verifies actual loops with refinement-only invariants, including
enumerated mutation and zip of two iter_mut values over disjoint slices. In a
zip test, use different input lengths. An adapter may consume an underlying
item without yielding a pair when its other input is exhausted. Full contracts
must follow each child iterator's actual transitions, not identify both
consumption histories with the delivered pairs. More general effectful adapters
require their own callback/effect contracts.

The loop proof must relate visited positions, values written, remaining access
and entry contents. A sum/increment example needs its actual machine arithmetic
contract, not an unqualified mathematical +1 in the presence of wrapping. The
[conditional-annotation milestone](../issues/conditional-refinement-annotations.md)
tracks the required internal proofs. Pending finals occur only inside proofs
or their proof-type propositions, as contracts.final.pending requires. A
standalone Prop containing them is ordinary logical data and is rejected.
The protocol introduces no global content lookup or ordinary ghost storage
of pending finals.

Milestone four is independent permission splitting for arenas and other APIs
that recover regions separately. That needs a region resource algebra and its
own authority/recombination argument; it is not required at the public interface
of the first three milestones. Internal proofs still owe disjointness.

## Evidence and references

The small Rust controls recorded in the issue test actual library behavior,
not this Locus protocol. Rust compilation, MIR liveness or a finite runtime
test does not establish the proof-only certificate semantics or consistency.
The existing two-element .open fixture remains open; exact final-state
elaboration and physical correspondence still need validation.

- [Rust slice APIs](https://doc.rust-lang.org/std/primitive.slice.html#method.get_disjoint_mut).
- [Rust HashMap API](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get_disjoint_mut).
- [Rust IterMut and remainder transfer](https://doc.rust-lang.org/std/slice/struct.IterMut.html).
- [Creusot's traversal and Resolve definitions](https://doc.creusot.rs/src/creusot_std/std/slice.rs.html#790-847)
  are precedent, not a soundness proof or a blanket import of that mechanism.
