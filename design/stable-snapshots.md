# Stable snapshots under shared access

**Owner-approved design record, 28 November 2026.** The owner requested this
decision be committed after review of the structural analysis, recursion and
diagnostics. RFC/specification reconciliation and compiler implementation are
pending. This record adds no trusted external designation and changes no
decided litmus outcome or default capture policy.

## Property and use

`StableSnapshot: Snapshot` is a compiler-derived property of a runtime type:
while a shared reference remains live, valid and readable, captures through it
have the same snapshot across every permitted intervening execution. The scope
includes other aliases, callbacks, destructors, other threads and external
activity. It is not limited to methods called on that particular handle.

A historical logical snapshot is always immutable. This property instead says
that another capture of the runtime object gives the same observation. Two
runtime types may share a logical snapshot type while only one has stable
captures. The property follows the capture recipe and its footprint, not merely
the resulting logical type.

Certified collection operations require the property where their guarantees
need it:

- stored keys `K`, to preserve their comparison/hash/order observations;
- borrowed query types `Q`, for both the query argument and the `&Q` returned
  when borrowing a stored key;
- hash builders `S`, together with the construction contract that repeated
  successful builds from the same observation give equivalent initial states.

The bounds belong on certified operations or evidence, not on the runtime
`HashMap<K,V,S>` or other container declarations. Naming, holding and using an
ordinary Rust collection must retain its existing requirements. Operations
needing less evidence may expose narrower contracts. General `Borrow<Q>` does
not acquire a stability bound merely because certified map lookup needs one.

The query matters because hashing one observation and comparing another does
not implement lookup for a single fixed query. The builder matters because
equal key traces require compatible initial states to give equal digests.
Stability of the builder alone does not establish its construction contract:
a hidden changing seed can leave a Unit observation unchanged yet fail that
contract.

## Structural derivation

Compute snapshot availability, the capture recipe and stability conditions in
one analysis, but retain them as separate conclusions. Snapshot existence does
not imply stability. The rules follow the actual observations:

| Capture component | Stability requirement |
|---|---|
| Ordinary included field or supported referent | Stability of the included observation, recursively |
| `Opaque<T>` or `UnsafeCell<T>` barrier | Stable Unit, without a payload stability bound |
| Reference edge cut to an address observation | Stability of the stored pointer value; no requirement on the unobserved referent |
| Ordinary logical field holding an earlier snapshot | Its fixed logical value; no claim that it tracks changing runtime storage |
| Abstract external observation | Explicit designated evidence covering all permitted interference |

Cuts can retain more than one component; analyze all observations the cut
recipe retains rather than marking the entire source field stable by name.
Likewise, maintained wrappers are not a whitelist: derive stability from their
actual structure, and separately verify that any logical fields correspond to
the storage their methods expose. A stable ghost field alone establishes no
such correspondence.

An external handle's immutable identity might have a stable designation even
when a contents observation does not. No method signature using `&self` alone
justifies an external designation. Any designation resting on trust must be
named through the existing RFC/trust process; none is added here.

## Ordinary-trait lowering

Stable Rust has no user-defined auto traits. Locus emits justified ordinary
trait implementations using its existing compiler-owned evidence mechanism.
It does not ask rustc to infer coinductive stability from a cycle of ordinary
trait bounds.

- Generic conditions become generated bounds where needed.
- A concrete stable type receives a justified implementation.
- A concrete unstable type receives no `StableSnapshot` implementation.
- An unsupported analysis receives no certificate and an explanation. It does
  not reject the ordinary Rust type or remove otherwise available snapshots.

For a recursive list with elements `T`, a naive field clause such as
`where Option<Box<List<T>>>: StableSnapshot` requires the property being proved
and can overflow rustc's ordinary solver (E0275). Analyze the recursive group
and reduce to conditions on the independent components, for example
`impl<T: StableSnapshot> StableSnapshot for List<T>`. This is justified
structural analysis, not permission for arbitrary evidence cycles.

For a known unstable concrete `External`, emitting
`impl StableSnapshot for Holder where External: StableSnapshot` causes E0277
at the implementation declaration, even if the property is never requested.
Omit that implementation rather than breaking ordinary `Holder` code.

Recursion through another crate's generic type needs its checked conditional
stability/capture metadata or designation. The analysis must handle generic
arguments, associated types, aliases, cuts and lifetimes consistently, without
changing the snapshot family after monomorphization. Polymorphic recursion may
be simplified when its conditions settle; otherwise withhold certification and
diagnose the unsupported inference. Do not invent a `T: 'static` requirement
merely to encode erased snapshots.

Like `Snapshot`, the property is protected from forged Rust marker impls.
Only checked compiler metadata or permitted library designations are evidence.
The public shape used for rustc typing is not by itself a certificate.

The [six Rust probes](../spikes/stable-snapshot/README.md) exercise recursive
bounds, concrete instability, normalized bounds and barriers. They do not
implement this analysis or prove the semantic property.

## Diagnostics and compatibility

Diagnostics identify the path to the relevant component and distinguish:

- an unstable observation, such as `Holder.connection` whose designated
  external state may change through shared access;
- a missing upstream designation or conditional prerequisite;
- stability not established because recursive analysis is unsupported.

The last case is not a proof that the type is semantically unstable. A missing
marker at the root is not an adequate explanation when the responsible field
or analysis step is known.

Published stability is part of a public type's compatibility promise. Adding an
unstable observed field can remove the implementation and break downstream
verified clients. A semantic-version lint and an author opt-out are deferred;
this decision adds no opt-out attribute or user-defined snapshot behavior.

## Collection obligations that remain

A map does not hold a literal Rust shared borrow of each key for its whole
residence. Its argument combines shared-access stability with encapsulation:
it exposes no mutable key reference, and its own moves and restructuring must
preserve the key observations. Removing, modifying and reinserting a key is the
initial mutation route. Update-and-reindex protocols are separate future work.

Comparison effects on erased caches are permitted if the method contracts are
proved. The separate equality/hash/order certificates must still describe the
actual selected methods. Native-wrapper correspondence, rebuilding observations
after mutable native-map access, and preserving collection validity on a panic
during rehash remain independent obligations. No new no-unwind guarantee follows.

The later permission design may support stability of selected observers even
when the whole snapshot changes (option C). The initial rule is the stronger,
structural whole-snapshot property (option A); it does not require every
supported snapshot to have that property (option B).

## Relationship to models and capture defaults

If a model is a pure logical function of the snapshot, equal snapshots imply
equal models. `StableSnapshot` therefore suffices for model-based observations
as well as direct snapshot contracts. It can be stronger than needed when a
model ignores changing fields; observer-specific stability is still the later
route. Stability never establishes that equality, hashing or ordering depends
only on a chosen model; that requires its own compatibility law.

The owner has flagged that the later model-default discussion is not reconciled
with RFC 0008's written snapshot-default rule. The
[capture and trait-observation reconciliation](../issues/model-capture-and-trait-observations.md)
tracks that mismatch. This stability decision does not choose between those
defaults or silently rewrite the existing model/snapshot examples.
