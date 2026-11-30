# Scoped editing of invariant-bearing places

**Owner-adopted design, 29 November 2026.** The owner selected `edit!`, approved
its use with and without proof fields, and requested publication. RFC 0002
decision 130 records the decision. Commitment 2 of the vision includes its
uniform unwind policy. Full spec/litmus reconciliation and faithful lowering
remain in [edit elaboration](../issues/edit-elaboration.md); this note is not
a claim that a Locus compiler checked these examples.

## Meaning and syntax

```locus
edit!(place => fields {
    // Work with individually valid fields; the whole owner is unavailable.
    result # { invariant_name: _ }
})
```

Read this as: borrow the fields, perform the update, establish the closing
proofs, and restore access to the certified whole. `fields` is a scoped view of
field places, not an ordinary `&mut Self` or a constructible record with the
owner's invariants. The view cannot itself be moved, stored or returned.
It grants neither field ownership nor an implicit move out of the parent.

For a struct with directly proof-typed fields, the closing named meta entries
correspond to those proof fields. They prove their propositions at the final
field versions; they are not assignments to automatically valid proof slots.
The scope yields its ordinary result only after closure. Extra user meta
results, nested owner labels and non-direct proof holders need the source rules
listed in the follow-up; no ambiguous binding is silently guessed.

Before entry, entry snapshots and proofs can be copied as historical evidence.
Inside, no current or future invariant may be obtained from the suspended whole,
its type, its proof fields, a snapshot projection, a model or an alias. A closing
proof cannot use eventual validity as a premise. Calls on individually valid
fields retain their own contracts. A nested invariant is not suspended merely
because its containing field is exposed: mutation must respect that field's own
rules as well.

## Why this exists

The motivating case is an in-place collection update involving several related
fields, such as an arena's items and root permission. The source can perform
push, permission update and split locally, then prove their final relationship.
It need not reorganize the representation into an ArenaState field or write a
separate helper only to establish that relationship.

```locus
// Sketch of the arena workload; helper contracts and resource proofs are omitted.
edit!(self => fields {
    // Push into fields.items, retaining its operation's evidence.
    // Update and split fields.root under its Resource laws.
    // Construct a handle from the returned fragment and index.
    handle # { valid: _ }
})
```

The explicit grouped-state/helper pattern remains valid and is the comparison
baseline. This construct is not required to authenticate content or make the
chosen content-fragment architecture sound.

## Scope, completeness and ownership

- A single composite acquisition covers the edited field places. This extends
  decision 125: constructing a tuple of mutable references to invariant-read
  fields was not already an admitted named acquisition.
- The whole owner and affected enclosing invariants are suspended. Every
  affected closing obligation must be discharged; editing a subplace cannot
  evade an enclosing invariant. Exact label binding for nested obligations is
  an elaboration gate, not permission to omit them.
- Each field remains initialized and individually valid whenever it is observed
  or dropped. Changing an owner relationship does not authorize a memory access,
  counterfeit a permission or waive an inner value's invariant.
- The final field state must satisfy all closing obligations. All field loans
  and their descendants must finish before the owner becomes available again.
  The initial form does not return a borrowed field or retain its loan elsewhere.
- `return`, `?`, or `break`/`continue` that exit the region are rejected initially.
  Control flow confined to an internal loop remains ordinary. `.await` is
  excluded; the body runs synchronously. A future cannot defer closure.
- No whole-owner move, capture, ordinary whole-owner method call or reborrow is
  admitted inside the incomplete scope. Keeping its address does not keep its
  certified logical identity available. Saved entry evidence remains historical.
- Ordinary privacy, sealed-data boundaries, borrow checking, movement, alignment
  and pinning rules still apply. The construct exposes no permission internals
  or fields of an opaque foreign type merely because a field view was requested.

## Types without proofs

Proof fields determine obligations, not eligibility. The initial aggregate
scope is structs and tuples with the required accessible fields, through normal
mutable places or ordinary `&mut` access. Enum variant patterns are deferred.
There is no automatic projection from `Pin<&mut Self>`; pin projections are
deferred. This is not a blanket ban on every `!Unpin` type or pinned wrapper field:
ordinary lawful `&mut` access retains its ordinary Rust meaning.

```locus
struct Counters { hits: u64, misses: u64 }
fn reset_misses(c: &mut Counters) {
    edit!(c => fields {
        fields.hits += 1;
        fields.misses = 0;
    });
}
fn set_pair(p: &mut (u32, u32)) {
    edit!(p => fields { fields.0 = 10; fields.1 = 20; });
}
```

No closing meta group is needed when there are no owner-level proof obligations.
The fields must still be individually valid and initialized. Adding an invariant
adds a closing obligation; it does not change the construct's unwind policy.
Ordinary mutation outside edit! keeps ordinary Rust unwinding.

## Unwinding and runtime cost

Every unwind escaping the protected body, including its local cleanup, aborts.
This holds even before the first mutation, when the invariant happens to remain
true, and when the type has no proof fields. There is no runtime proposition
test and no completeness flag deciding whether to abort. Fallible preparation
that should unwind normally belongs before the region. A panic caught entirely
inside the region does not cross its boundary, but closing proofs remain owed.

Evaluate the target once and complete preparation before granting destructive
access. Protection must be in force before access can invalidate the owner and
remain through body cleanup. No invalid owner or affected enclosing owner can
be observed or dropped first. The scope does not roll back writes. Its internal
protection cannot be forgotten or moved out by user code.

The checking expansion, executable expansion and exported Rust must implement
the same policy. Scope cleanup and closure of field loans precede exposing the
ordinary result or using the whole owner. Proofs themselves remain erased.
The earlier acquisition spike shows possible lost tail calls and unwind
metadata; it does not measure this new construct or prove a fixed cost per
block. Under panic=abort no additional unwind interception is needed. No
trusted no-unwind guarantee or new active trust entry is introduced here.

## Relation to the other APIs

| Intent | Interface |
|---|---|
| Change an unrestricted field | Ordinary Rust assignment |
| Replace the whole owner | Assignment or mem::replace with a valid new value |
| Borrow and edit related fields | edit!(place => fields { ... }) |
| Consume a record without custom Drop | Ordinary Rust destructuring |
| Consume a custom-Drop owner into fields | The separately tracked dismantling operation |
| Destroy an owner | Drop and the separate terminal-cleanup protocol |

The separately reviewed, still-proposed consuming spelling is
`let Owner { buffer, metadata, .. } = dismantle!(self);`. It is pattern-directed
compiler destructuring in that proposal, not an ordinary expression returning
another Owner. The intended operation suppresses outer Drop once, transfers
components with entry observations, and keeps proof evidence historical.
It would add no abort-on-unwind policy; ordinary
field cleanup can still panic or abort. Visibility, Pin and omitted-field cleanup
must follow [the dismantling issue](../issues/resource-owner-dismantling.md).
The edit! adoption does not adopt that source form, close that protocol or adopt
a consuming edit!(move ...).

## History and reconciliation

Decision 51's open! was withdrawn by decision 67. Decision 125 admitted only
one named acquisition. The owner now permits the explicit composite edit!
scope; this is an intentional extension, not merely renamed existing syntax.
The old issue history remains intact. The vision's runtime exception is widened
to say acquisition calls and explicit edit! bodies, including proof-free ones.

The designated construct must be identified without changing the meaning of
an unrelated Rust macro named edit. Macro recognition, source elaboration,
conditional obligations, runtime proof-holder representation and the exact
checking/export lowering are validation gates. The old spec and litmus remain
the pre-edit baseline until the coordinated migration; no decided example is
silently reclassified and no generated view is treated as already implemented.

The next owner discussion is [several returned mutable loans](../issues/resource-loan-composition.md).
An edit! scope ending all its loans does not solve that distinct problem.
