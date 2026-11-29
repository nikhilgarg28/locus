# Model capture, closed snapshots and standard-trait observations

**Owner-approved design record, 28 November 2026.** This records the decisions
reached after the capture ergonomics study and Claude's review, including the
owner's final request that bounded integer snapshots have fixed `==` equal to
`===`. It settles the capture/model direction discussed as I23/I24 in the
[standard-library discussion ledger](https://chatgpt.com/space/page_23235d6240b881919c6d8a182c29fd09).
The next substantive item there is I09, the permission core.

**Reconciliation status:** this note is the canonical decision record, not a
claim that the older RFC bodies, specification or decided examples have already
been migrated. In particular, vision commitment 5, RFC 0008 and `spec/models.md`
still describe snapshot-default capture. The
[reconciliation issue](../issues/model-capture-and-trait-observations.md) records
the required coordinated migration. No RFC status, spec rule, trust entry or
decided litmus outcome changes in this recording commit. Source examples here
are design notation, not compiled or kernel-checked programs.

## Models are the default abstraction

A supported runtime type may declare or derive one ordinary coherent Model
implementation. There is no fallback to its snapshot and no universal Model
implementation. Ordinary Rust code remains usable without Model or Snapshot.

```locus
trait Model: Snapshot {
    type Output: Logical;
    logic fn model(s: Snap<Self>) -> Self::Output;
}
type ModelOf<T> = <T as Model>::Output;
```

The function is pure and total on its snapshot domain, including hypothetical
snapshots. A model need not retain every representation detail. Its meaning and
type are public API; useful correspondence with executable operations comes
from checked contracts, not from the name Model. An implicit runtime capture
uses this function. Already-logical values are used as themselves and are not
implicitly remodeled.

Missing Model evidence blocks implicit model capture, not ordinary runtime use
or an explicitly supported snapshot observation. The diagnostic points to
`derive(Model)`, a Model implementation, and `snap!(...)` as appropriate. A
representation-only generic contract can require only `T: Snapshot`.

## Observation forms select place, time and representation

For an available runtime observation of `T`, the forms are:

| Form in logical code | Observation | Type |
|---|---|---|
| `x` or `model!(x)` | Model at the current/entry observation | `ModelOf<T>` |
| `snap!(x)` | Snapshot at that observation | `Snap<T>` |
| `final!(r)` or `model!(final!(r))` | Model at the end of the designated mutable loan | `ModelOf<T>` |
| `snap!(final!(r))` | Snapshot at that loan's end | `Snap<T>` |

The surrounding contract rules determine entry versus current values. References
observe their supported referents. `final!` is the loan-indexed observation
already used by contracts, including outstanding reborrows; the loan may end
after the function returns. Pending final values remain restricted to proofs
and their propositions and cannot escape as ordinary logical data or control
runtime execution.

These forms receive compiler elaboration, not ordinary argument evaluation.
The compiler selects snapshot versus model before elaborating the observation:
`snap!(final!(r))` never tries to recover a snapshot from a model. A typed
internal loan token can carry the type without reborrowing a suspended parent;
Locus still checks the token's loan identity and proof-only use. The adopted
I01 acquisition, evidence and unwind rules are unchanged.

Both checkpoint forms work in runtime bodies without an enclosing `logic!`:

```locus
let old_snapshot = snap!(x);
let old_model = model!(x);
```

Their bindings are logical and erased. They do not move `x` or execute a runtime
snapshot-building function. `let old = x` remains an ordinary Rust move/copy.
For an already saved snapshot, `T::model(old_snapshot)` names its originating
type explicitly; the snapshot family need not be invertible.

### Field paths

An explicit capture operand may be a root followed by inert structural field
or tuple projections and supported built-in reference projections. The operation
runs no getter, user `Deref` or `Index`, arbitrary expression, or raw-pointer
traversal. Privacy, initialization, readable-place, barrier and loan rules still
apply. An executable access must be performed and bound in runtime code first.

```locus
p.field                 // Field of the parent's model.
snap!(p.field)          // Snapshot of the runtime field place.
model!(p.field)         // Model of the runtime field place.
snap!(p).field          // Field of the parent's snapshot.
```

Thus a readable sibling can be captured even when another field is mutably lent:

```locus
let loan = &mut p.left;
let before = model!(p.right);
*loan = 3;
let unchanged: @(model!(p.right) === before) = _;
```

Unqualified `p.right` does not silently take this route if the parent model is
unavailable. The old sibling example therefore requires an expectation change
even though its useful capability is retained.

At the same observation point, ordinary **uncut** fields obey
`snap!(p.field) === snap!(p).field` whenever both observations are available.
A successful structural Model derive can also expose the corresponding
`model!(p.field) === model!(p).field` lemma. Neither statement is unconditional
across `CutSnap`. A derive cannot reconstruct a full child model from information
the parent's snapshot omitted; it must reject that unsupported derive or use a
separately specified abstraction, never traverse runtime memory while modeling.

### Validity and historical evidence

A captured model `m` retains its link to the historical snapshot `s`:
`T::valid(s)` and `m === T::model(s)`. Later runtime mutation does not change
either logical value or redirect the equation to the new snapshot.

This evidence and checked public library lemmas establish compound properties,
such as every element of a `Vec<u8>` model lying below 256. The compiler does
not promise to infer every invariant of an arbitrary Model function or unfold
private definitions outside their visibility. A hypothetical snapshot has only
the validity its type or supplied proofs justify, and grants no memory authority.

## Snapshot representations are closed

The compiler owns snapshot recipes and capture. No user implementation, derive
or field attribute can replace them. Generated aggregate snapshots and reserved
machine snapshot carriers have a fixed compiler/library API: user inherent and
trait implementations on those types are forbidden, including through aliases.
Ordinary Rust coherence still runs, but cannot enforce this policy alone when
a generated nominal type happens to live in the user's crate. Checked metadata
must distinguish authorized implementations from writable Rust marker impls.

Named free logical observers are allowed. Authors can expose private
representation information through those functions under ordinary visibility
rules, and use the observations to define an extensible model. Merely aliasing
`Snap<Foo>` as a model does not reopen it. `derive(Model)` produces an ordinary
distinct logical type, not an alias to the generated snapshot.

The policy follows type identity, not spelling or provenance. If ordinary
logical `L` has `Snap<L> = L`, it retains its ordinary operations and trait
extension rules. `Nat` does not become closed when it is used as a snapshot.

Structural composition, privacy, declared reference cuts and footprints remain
part of capture. `UnsafeCell<T>` and `Opaque<T>` contribute `Unit`; their hidden
payloads cannot be recovered by a model or by equality of snapshots. Raw pointer
observations confer no access rights. Not every foreign or unsupported runtime
type automatically acquires a snapshot.

## Sameness, equivalence and machine snapshots

`===` is non-overridable logical sameness and permits substitution. On ordinary
logical/model types, `==` selects the type's PartialEquiv relation; Equiv adds
reflexivity. User equivalence does not permit arbitrary substitution. The laws
hold on all inhabitants of the logical domain, not only realizable captures.

Generated aggregate snapshots receive no overloaded equality, ordering or
arithmetic operators. **The owner selected a fixed exception for bounded integer
snapshots:** `NatN` and `IntN` provide `==` with exactly the meaning of `===`.
The library may expose this through a fixed checked equivalence implementation
whose relation is sameness; users cannot replace it. This adds no second numeric
relation and no cross-width comparison or arithmetic coercion. It does not add
`==` to every aggregate snapshot or change IEEE equality on float models.

For example, `Snap<u16> = Nat16`, the bounded logical values from 0 through
65535, while `ModelOf<u16> = Nat`. Signed integers use corresponding bounded
snapshots and mathematical Int models. Primitive capture retains access to the
range theorem. Target-dependent widths and the exact floating-point snapshot
inventory still need specification.

Bounded snapshots have no `+`, `-`, `*`, `<`, `<=` or other arithmetic/ordering
operator implementations. Their fixed API uses named **logic functions**, not
runtime methods:

| Named operation family | Meaning |
|---|---|
| `as_nat` / `as_int` | Mathematical interpretation with a range theorem |
| Bounded construction from Nat/Int and a proof | Construct a representable logical value |
| `cmp` | Compare the mathematical values |
| `wrapping_add`, `wrapping_sub`, `wrapping_mul` | Fixed-width modular arithmetic |
| `checked_add`, `checked_sub`, `checked_mul` | Logical optional result indicating representability |

For Nat16, `a.wrapping_add(b).as_nat()` equals
`(a.as_nat() + b.as_nat()) % 65536`. A successful checked addition gives the
unreduced sum. Division, shifts and signed exceptional cases require explicit
total contracts; logical code cannot inherit panic behavior. The complete
primitive inventory, definitions and proofs remain library work, not new axioms.

```locus
logic! { x + 1 }                    // Runtime x:u16 captured as mathematical Nat.
logic! { snap!(x).as_nat() + 1 }     // Explicit mathematical interpretation.
logic! { snap!(x).wrapping_add(snap!(y)) } // Nat16 result.
```

Runtime arithmetic retains Rust's actual wrapping/panic semantics. Capture does
not assert that runtime arithmetic equals unbounded model arithmetic. Old
representation proofs using snapshot integer operators need named operations,
mathematical conversion or an observer; the prior ergonomics spike did not
measure this new verbosity.

## Independent derives

The selected helper-attribute spelling is:

```locus
#[derive(Model, PartialEq, Eq)]
#[model(derive(PartialEquiv, Equiv))]
struct Point { x: u32, y: u32 }
```

`derive(Model)` generates the ordinary logical record/enum and its pure mapping,
field-wise where the required models exist. Generic evidence is conditional; it
does not impose a Model bound on the runtime declaration. A custom mapping may
choose another abstraction. Cuts and proof-dependent fields must satisfy core
typing and totality; model derivation cannot automatically transport an invariant
whose necessary representation observations were discarded.

`#[model(derive(...))]` requests logical derives on that generated type. Without
it, Model derivation supplies no equivalence or ordering implementation. A
handwritten Model chooses an existing output type and uses its own implementations;
the helper does not mutate or take ownership of that arbitrary output type.

Native `derive(PartialEq)` and `derive(Eq)` retain their Rust meaning, including
when no model exists. Correspondence certificates are separate checked products,
available only under the evidence/proofs that justify the actual implementation.
Generating two structural bodies is not itself a proof of their agreement.
The helper permits handwritten runtime code with a derived logical relation,
or a native derive certified against a handwritten model relation. Custom
implementations on `ModelOf<Point>` remain possible without duplicating its
record, subject to ordinary coherence and no conflicting requested derive.

For example, derived equality of a runtime byte field agrees on actual models
with either equality of its Nat model field or equality modulo 256. Those two
lawful extensions differ on hypothetical model values. Native derivation must
not silently choose the model type's one logical equivalence implementation.

## Standard traits and collections

The [meta-result and refinement architecture](meta-results-and-refinement.md)
remains: one native implementation, ordinary Rust signatures/bounds, and checked
conditional certificates. Contracts selected statically supply erased facts on
normal return. These decisions add no runtime proof-producing twin or hashing
intrinsic, and promise neither termination nor panic freedom.

| Trait/capability | Observation and contract |
|---|---|
| PartialEq / Eq refinement | Runtime comparison agrees with logical equivalence on operand models. Eq requires the model's reflexivity as well; companion overrides also need certification. |
| PartialOrd / Ord refinement | Runtime comparison agrees with logical model ordering; Ord's Equal case matches the selected equivalence. |
| Clone refinement | Preserve the model by `===`. Whole-snapshot preservation is an explicit stronger contract, not implied by PartialEq or by model equality. |
| Hash / EquivHash | Each runtime type owns a trace over its model. The actual method is certified against it; equivalent keys have equal traces. |
| Hasher / BuildHasher | Ordinary refinements describe abstract state transitions and construction consistency. Precise implementation contracts may additionally use snapshots. Stability alone does not prove repeated construction starts equivalently. |
| Borrow | A pure projection on snapshots, with a certificate on the actual native borrow implementation. |
| BorrowEquiv / BorrowHash / BorrowOrd | Separate compatibility of the projected value with model equivalence, hashing and the full comparison result. Hash lookup needs equivalence and hash compatibility; tree lookup uses full order compatibility. |
| Permissions / StableSnapshot | Snapshot-level state and stability. Certified operations carry the needed bounds on keys, queries and builders; ordinary container declarations do not. |

The refined traits imply the required Model evidence; a generic caller should
not repeat it merely to obtain the same certificate. Associated-type supertrait
bounds are the tested simple encoding for the model's relation evidence. The
general lowering still needs validation. Native-only calls remain available
under their original bounds without logical correspondence facts.

Collection models compose element models, for example
`Vec<T> -> Seq<ModelOf<T>>`. Compound logical equivalence lifts component
relations where provided. A standard-shaped runtime map uses the key model's
Equiv as policy, conceptually `Map<ModelOf<K>, ModelOf<V>, ModelOf<K>>`, not the
logical Map's default Same. Logical maps and collections with explicit comparators
retain their explicitly selected policies. The earlier snapshot-domain EqOf
direction in [borrowed lookup](borrowed-lookup.md) is replaced for these aligned
standard-shaped interfaces; Borrow's primitive projection remains on snapshots.

## Migration and remaining gates

RFC 0002 decision 129 records authorization. Migration must update vision
commitment 5, RFCs 0001–0008 where affected, the capture/core/trait/collection
rules and their examples together. The
[reconciliation issue](../issues/model-capture-and-trait-observations.md) contains
the concrete inventory categories and confirmed outcomes. Decided changes need
the normal `expectation-change` label and a complete per-example justification.

No existing decided outcome is rewritten in this recording commit. The two
paired study crates, their counts and executable probe logs remain historical
evidence: they used mathematical integer snapshots and do not validate the new
closed bounded snapshot API or the new intrinsic elaboration.

Open implementation work includes protected type/trait registration through
aliases and foreign metadata; observation selection before model application;
cut-aware generic/recursive/proof-dependent derives; complete standard trait
method inventories; primitive float/target-width rules; compound range lemmas;
and the finite integer library. Model preservation still does not transport
arbitrary representation proof fields. Permission ownership, deallocation,
shared-state protocols and unwind guarantees remain their own issues.

Closed snapshots reduce competing semantic interfaces, not all specification
mistakes. Omitting `snap!` can silently weaken a positive sameness postcondition
from representation preservation to model preservation. Public observation
diagnostics should expose that choice; no universal typo detection is claimed.
