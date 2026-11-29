# Grouped mutable loans and iterator composition

**Reviewed direction, 29 November 2026; exact rules remain proposed.** This
develops RFC 0009 section 6. It records the converged sequence from the owner
discussion and supplied reviews, not completed Locus verification or a new
active trust entry. The decision and validation record is
[resource-loan-composition](../issues/resource-loan-composition.md).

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

The exact access-end and certificate rule is
[iterator-loan-resolution](../issues/iterator-loan-resolution.md). It remains a
gate, not a consequence of the word liveness or a user-forgeable Resolve law.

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
