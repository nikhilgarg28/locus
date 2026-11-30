# Temporarily incomplete invariant-bearing places and repair regions

- **Kind:** decision
- **Status:** closed
- **Closed by:** the owner
- **Blocks:** ergonomic multi-field mutation and conditional invariant maintenance
- **Rules:** `contracts.invariants`, `contracts.invariants.reads`, `contracts.invariants.assignment`, `contracts.invariants.observed`, `contracts.invariants.acquisition`, `contracts.invariants.acquisition-unwind`, `contracts.final.pending`

## Decision and remaining work

The owner adopted [edit!](../design/scoped-editing.md), recorded as RFC 0002
decision 130. It exposes field places under one composite acquisition, suspends
the whole owner and all affected enclosing invariants, and restores them from
closing proofs before normal exit. Structs and tuples without proof fields are
also eligible; they need no closing meta group. An unwind escaping the protected
body or its cleanup aborts uniformly, even before mutation or without proofs.
No runtime test of an invariant or incomplete-state flag selects that behavior.

The initial form admits no escaping field loan, outward control-flow exit or
await, and no automatic Pin projection. Privacy and Rust movement constraints
remain. Consuming dismantling and terminal destruction are separate operations.
Unsettled source boundaries, coordinated spec/litmus migration and faithful
lowering remain in [edit-elaboration](edit-elaboration.md). Closing this decision
does not claim those tasks are complete. The next owner discussion is
[several returned mutable loans](resource-loan-composition.md).

The earlier [opening-invariants issue](opening-invariants.md) remains closed by
I01 and its history is preserved. **This adoption explicitly revisits the
semantic restriction in RFC 0002 decision 67.** It is a
broader mechanism than immediate preservation at one acquisition call's return.
Related work includes [terminal destruction](resource-owner-dismantling.md),
[pledges and unwind contracts](invariant-loan-extensions.md),
[conditional annotations](conditional-refinement-annotations.md), and
[authenticated typed contents](resource-stamped-contents.md).

## Historical decision revisited

[RFC 0002](../design/rfcs/0002-logical-layer.md) decision 51 introduced an open!
region with field updates, whole-owner observation restrictions and abort on
escaping unwind. Decision 67 withdrew it, recording the owner's instruction:

> We will not support temporarily breaking an invariant while retaining the object's certified identity.

Decision 125 later adopted only I01's narrow acquisition. Calling the new state
an incomplete place rather than an opened invariant clarifies that no certified
whole value is available, but does not by itself avoid revisiting decision 67:
multi-operation in-place mutation and its unwind policy are still a new choice.

The motivations to assess are local multi-field updates, less forced grouping
into State records/helpers, preservation of existing layouts, and conditional
invariant maintenance. The arena's grouped helper already works in the spike;
compare against that baseline rather than claiming repair regions are required
for the chosen content-fragment architecture.

## Original question and alternatives

The following alternatives record the investigation before adoption. The
decision above and canonical design supersede their conditional-unwind
candidate: edit! protects the whole body uniformly, not only an inferred
incomplete interval. The original direct-assignment workload below remains
rejected outside an explicit edit! scope.

May a field update make an invariant-bearing runtime place temporarily
incomplete, like a partially moved or initialized place, until all affected
proof fields are reestablished? Could the compiler protect that interval by
aborting if unwinding escapes before repair?

The old proof remains true about the old field versions. It does not become a
false proof, change its proposition, or certify the modified aggregate. An
incomplete place must not be an ordinary logical/runtime value of the certified
whole type. Independent valid fields may remain usable.

```rust prose proposed workload, rejected by today's assignment rule
struct Pair {
    left: u32,
    right: u32,
    total: @(left + right === 100),
}

p.left = 30;   // candidate transition: p becomes incomplete
may_panic();
p.right = 70;
p.total = _;   // prove the proposition at current versions; complete again
```

The example is illustrative and unchecked; it does not adopt syntax, a trigger,
or a permission to invalidate an invariant outside an explicit region.

## Options

1. Keep I01 and whole-value reconstruction. Package multi-field transitions in
   one helper returning the immediate preservation relation.
2. Explicit repair regions over exclusively owned places. Permit field updates,
   require repair before normal exit/escape, and abort on an unwind crossing an
   incomplete region's boundary.
3. Infer incomplete intervals from assignments and mutable access, with the same
   observation/unwind restrictions. This needs more control-flow analysis and
   may make abort behavior less visible in source.
4. Restrict incomplete intervals to proved no-unwind operations, or design
   verified exceptional repair. These depend on the separate effect/exception
   questions and must not infer no-unwind from normal-return contracts.

The investigation recommended option 2; the owner has now adopted its explicit
scope with the uniform boundary above. Destruction of an incomplete aggregate by dropping only valid parts
may be a separate restricted case; ordinary whole-owner Drop is not justified.

## Historical runtime protection candidate

The old candidate below considered flags and protection only while incomplete.
Those choices were not adopted. The canonical design protects every edit! body
and its cleanup, with no dynamic validity test or flag.

- Arm compiler-controlled protection before granting access that can invalidate
  the owner, including before a destructive borrow, not merely after a write.
- The proof is erased. Reaching a statically verified repair point lets lowering
  disarm the protection; it does not evaluate the proposition at runtime.
- An unwind crossing the protected boundary while incomplete aborts before
  cleanup can observe/drop the invalid whole owner or an affected enclosing
  owner. A plain user guard is insufficient without this cleanup-order argument.
- A panic caught inside the region does not cross that boundary; recovery must
  retain incompleteness until actual repair. No whole-owner access is restored
  merely because the panic was caught.
- Reject normal exits, moves/escapes and suspension with outstanding repair
  obligations in an initial version. Compiler protection cannot be forgotten,
  moved away or disarmed by user code.
- Static control flow may suffice; branches can require runtime validity flags.
  No proof object or heap allocation is intrinsically required, but cleanup
  metadata, flags and optimization costs must be measured. Under panic=abort,
  additional unwind protection is unnecessary.
- The same observable policy must hold in checking/runtime expansions and
  export mode. Any exception to erasure behavior must be explicitly specified.

## Questions and adversarial acceptance workload

1. Specify affected proofs and enclosing owners from elaborated dependencies.
   Block whole captures, models, type-derived invariant facts, aliases and
   callbacks, not only direct reads of the stale proof field. Preserve frozen
   entry evidence and access to genuinely independent valid fields.
2. Define branch joins, loops, nested regions, early return, `?`, break/continue,
   field reborrows and reference replacement. One repaired branch must not
   certify an unrepaired branch. Repair cannot rely on eventual whole validity.
3. Exercise panic before invalidation, during update, after repair and caught
   inside the region. Include parent/enclosing Drop that reads the invariant,
   remaining field destructors, and cleanup that itself panics. A vector whose
   len precedes element initialization is a concrete unsafe-drop counterexample.
4. Check ordinary proof-field repair and conditional invariants under stronger
   evidence. Native obligations must not use conditional facts; calls through a
   weaker interface must still preserve applicable object invariants.
5. Determine the relation to I01 and terminal cleanup. A broader interval is not
   merely the existing acquisition guard: it spans multiple operations. It
   cannot automatically authorize field moves forbidden by Rust or violate Pin.
6. Returned mutable loans need a separate deferred-repair protocol if admitted.
   Lifetime annotations are not cleanup callbacks; reborrows, escaped references,
   forget and unwind do not automatically discharge a repair obligation.
7. Show an arena/grouped-state update and a two-field record repair. Compare
   source ergonomics, diagnostics and generated cleanup with the current helper
   approach before adopting the broader mechanism.

Incomplete-place tracking does not authenticate a content token, justify a
physical read/write, or permit a resource update that fails frame preservation.
Those obligations remain with the resource algebra and memory bridge.

## Log

### 2026-11-29, owner discussion following PR 31 typed-content work

The owner proposed treating a dependent proof as stale after field mutation,
analogous to a partial move, and asked whether generated runtime guards could
abort on panic before repair. The discussion identified static incompleteness
tracking plus an abort-on-escaping-unwind interval as a candidate, with no
runtime evaluation of proof propositions.

The owner then asked:

> Can you please store this as maybe the next issue to work on?

Recorded as the next discussion after authenticated content correspondence.
No language rule, trust entry, or decided example changes with this record.

### 2026-11-29, current discussion and explicit decision-67 comparison

The owner settled the reviewed content-fragment architecture and requested the
next issue. Claude noted that option 2 resembles decision 51's withdrawn open!
region. The head now explicitly cites decision 67 and distinguishes preserving
the old issue's history from reconsidering its semantic restriction. The owner
has not yet chosen a repair-region policy or syntax.

### 2026-11-29, owner adopts edit! and requests publication

After selecting edit! and discussing its use on types without proof fields,
the owner said:

> Great - let's consider it adopted, push it in PR in background and open the next issue

Record the explicit composite acquisition and uniform protected-body unwind
policy, including proof-free structs and tuples, in RFC 0002 decision 130 and
vision commitment 2. This closes the architecture decision. Source elaboration
and validation stay open in edit-elaboration; several returned mutable loans
are the next discussion. Existing logs and decided example outcomes are intact.
