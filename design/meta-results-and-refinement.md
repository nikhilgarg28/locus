# Locus meta results and trait refinement design

**Owner-approved design · 28 November 2026.** RFC reconciliation is pending. This note does not mark any repository RFC accepted or change the existing specification and litmus expectations. RFCs 0006 and 0007 retain their draft status until their revisions are reviewed and accepted through the repository process.

The canonical design below records the settled direction. Its migration into RFCs, specification rules and examples is tracked in [Meta results and refinement reconciliation](../issues/meta-results-refinement-reconciliation.md). The [reviewed design page](https://chatgpt.com/space/page_14067a92b7d4819198cdf0f83fd1673c) is its source.

Locus connects Rust methods to logical specifications through meta results and trait refinement. A method has one runtime implementation and may return additional erased logical values and proofs. Refinements attach stronger contracts to that same implementation without changing its Rust calling signature. Verified callers receive the contract they select; ordinary Rust uses the runtime interface without access to logical evidence.

## Meta results

A runtime function may declare a meta result after its ordinary result. The separator is `#`. A meta result is either positional, `# (...)`, or named, `# {...}`. Every entry has a logical type; proofs retain the type spelling `@(P)`. Logical witnesses, such as an index or sequence, are permitted alongside proofs. No runtime value is stored in this result.

The meta separator is written with whitespace on both sides: `value # {...}`, never `value#{...}`. The formatter keeps `#` on the preceding expression or signature line and wraps inside the meta group. Locus source examples use `locus` code fences, which avoid rustdoc's convention of hiding Rust-code lines beginning with `# `. When a Rust-tagged display example needs a leading literal `#`, rustdoc's `##` escape is documentation syntax only. Macro generators emit separate tokens; spacing does not make meta syntax an ordinary Rust expression or pattern, so the existing Locus macro boundary still applies.

```locus
fn halve(n: u32) -> (q: u32) # {
    rem: Nat,
    equation: @(n === 2 * q + rem),
    bounded: @(rem < 2),
} {
    (n / 2) # {
        rem: n % 2,
        equation: _,
        bounded: _,
    }
}

let q = halve(n); // proofs available anonymously; rem has a hidden binding
let q # { rem, .. } = halve(n);
let q # { rem: remainder, equation: eq, .. } = halve(n);
```

Meta initializers are logical expressions, checked using the ordinary capture rules. Their expressions are pure, total and erased; `_` requests proof search. A runtime call that produces a proof is evaluated before the meta initializer, and its result may then be supplied. Erasure never removes that call or its effects. Preconditions remain ordinary proof parameters and retain their existing boundary restrictions.

Explicit returns and tail expressions supply the declared meta result: `return value # {...}` or `value # {...}`. Every normal exit must establish the contract, including exits introduced by `?` or macro expansion. If the supported elaboration cannot establish an implicit exit's obligations, the source must use an explicit return; no exit silently bypasses them. Panics, divergence and unwinding supply no normal-return evidence.

Later entry types may depend on earlier entries and on the ordinary result. Entries are checked in declaration order. Result proofs concern captured input and output versions, including final-loan terms where the existing loan rules permit them. The guarantee is partial correctness: a normal return establishes the results; the signature does not promise termination or panic freedom.

```locus
// Positional form of the same result.
fn halve_tuple(n: u32) -> (q: u32) # (
    rem: Nat,
    @(n === 2 * q + rem),
    @(rem < 2),
) {
    (n / 2) # (n % 2, _, _)
}

let q # (remainder, equation, _) = halve_tuple(n);
```

| Form | Interface and binding |
|---|---|
| Positional `# (...)` | Entries bind by position. Signature binders allow dependencies but are not public labels. `_` skips an entry and `..` skips remaining entries. |
| Named `# {...}` | Every field has a label and type. Patterns support shorthand, `label: local` renaming and `..` for unbound fields. Labels are part of the public contract. |
| No meta pattern | The caller leaves entries unnamed. Direct proof entries still enter the logical context. |

Named results are the library convention for public traits and extensible contracts. Positional results suit small interfaces. A method keeps its chosen form throughout a refinement chain. Refinements preserve inherited entries and their dependencies, appending tuple entries or adding fresh named fields. Changing an inherited field's type, meaning or label is not refinement. Adding fields can affect exhaustive patterns; `..` accommodates additions.

## Assignment to mutable locals

Without `let`, the same syntax assigns results to existing mutable bindings: `q # { rem, equation, .. } = halve(n);` or `q # (rem, equation, _) = halve_tuple(n);`. Named fields may target differently named locals, as in `quotient # { rem: remainder, equation: certificate, .. } = halve(n);`. Mutability belongs to each destination's declaration; the assignment contains no `mut`.

```locus
let mut n = 0u32;
let mut q = 0u32;
let mut rem: Nat = logic! { 0 };
let mut equation: @(n === 2 * q + rem) = _;

n = 27;
// equation still describes the earlier versions until reassigned.
q # { rem, equation, .. } = halve(n);
// equation now proves the relation for n = 27, q = 13, rem = 1.
```

The right-hand side is evaluated once. Runtime assignments preserve Rust's evaluation order, drops and unwinding. Assigned logical witnesses receive new versions, and each proof destination is checked against its existing proposition template at the resulting versions. This does not make runtime writes atomic or permit temporarily invalid invariant-bearing values. Effects between the call and completed assignment are accounted for by the existing version and frame rules.

A bare mutable proof local follows the existing mutable-proof rule: its proposition template is fixed by its declaration, and each explicit assignment must establish that template for the current versions of its dependencies. The assignment cannot change the template to an unrelated proposition. Copies of an older proof remain about older versions. This rule does not generalize to arbitrary containers holding proofs; their declared proposition types retain the existing restrictions.

Omitting a proof destination leaves that named proof local unchanged, even though the call's new anonymous proofs are available. Input and output versions stay distinct: in `n # {...} = halve(n)`, the returned equation relates the old input to the new quotient. It cannot treat both occurrences as the new value. Loop-invariant obligations remain explicit under the ordinary loop rules.

Initially, assignment destinations are local variables or discards; duplicate destinations are rejected. Arbitrary fields, indexing and dereferences are deferred. This form never bypasses the rules for rebuilding invariant-bearing aggregates, borrowing proof locals, closure assignments or pending final values.

## Facts available to callers

After a call returns normally, each directly proof-typed meta entry of the selected contract enters the logical context anonymously. Binding a proof gives it a name; skipping its name does not remove the fact. A logical witness has a binding specific to that call even when unnamed, so dependent proofs remain well typed. The compiler does not recursively extract every proof contained in an arbitrary logical value or automatically call trait lemmas.

Facts obey ordinary control-flow scope and value versioning. A fact learned on one branch is not assumed unconditionally after a join. Updating a runtime place does not change the meaning of a fact about its earlier version. Existing restrictions on pending `final!` terms remain: making a proof available never permits a final value to escape into ordinary data.

Each call selects one static contract view. It receives that contract's meta results, including inherited guarantees. A stronger concrete implementation contributes no additional facts merely because it is known during monomorphization or inlining.

| Call selection | Available guarantees |
|---|---|
| `<T as Tr1>::m(...)` | The contract of `Tr1::m`, including ancestors. |
| `<T as Tr2>::m(...)`, where `Tr2` refines `Tr1` | The contract of `Tr2::m`, including `Tr1`. |
| Generic call with only `T: Tr1` available | `Tr1` guarantees, even when instantiated with a type implementing `Tr2`. |
| Unqualified call with comparable applicable refinement views | The strongest applicable view supplied by source-level bounds or method lookup. |
| Unqualified call with incomparable applicable views | Qualification required. |
| Explicit call through the ordinary Rust base trait | No refinement meta results. Language-defined builtin facts remain available where applicable. |

Operators use their designated Locus refinement as the static contract view when its evidence is available; otherwise they have their ordinary Rust contract. Stronger custom refinements require an explicit method call. Thus `if a == b` can combine the selected equality bridge with the branch's boolean fact without a separate proof binding. Neither proof search nor the availability of a desired proposition selects an implementation. The distinction from explicit method selection is intentional: under `T: StrongEq`, where `StrongEq` refines the designated `PartialEq`, `a == b` receives the designated comparison contract, while `<T as StrongEq>::eq(&a, &b)` receives the stronger contract.

## Trait refinement

`trait R: Supers refines B` declares a stronger interface to the runtime implementation of `B`. `R` implies `B`, may add logical members and laws, and may add meta results to methods. A law is an ordinary logic function returning a proof. Refinement adds no runtime method, parameter or precondition.

Every listed method matches the base method's runtime receiver, parameters, result, generics and lifetimes. Its bounds and where clauses have the same runtime projection; conditional refinement may require additional logical evidence as described below. Associated runtime types, constants and their runtime constraints are preserved. Logical supertraits provide evidence, while the runtime projection of the supertrait requirements remains compatible with the base trait. Only strengthened methods are redeclared; unlisted methods keep their inherited contracts, including defaults. A new native provided method acquires no guarantee automatically.

```locus
trait Measure {
    fn measure(&self) -> usize;
}

trait SizedMeasure refines Measure {
    fn measure(&self) -> (n: usize) # {
        positive: @(n > 0),
    };
}

trait LargeMeasure refines SizedMeasure {
    fn measure(&self) -> (n: usize) # {
        positive: @(n > 0),
        large: @(n > 10),
    };
}
```

An implementation's declared contract matches its trait's contract, with the usual substitutions. The compiler checks every meta result against the actual runtime body. Generated native implementations execute that body with logical code erased; there is no independent unchecked twin. Relational guarantees are supported directly, including mutation, returned loans and model-preserving cloning. No logical reading that determines the entire result snapshot is required.

Each refinement declaration has one parent. Standard traits have designated library refinements, which user refinements extend. There is one runtime implementation for a complete Rust trait reference, including `Self` and trait arguments, but there may be multiple checked certificates about it. The source implementation proves its declared chain. Initially, an additional sibling certificate is derived from an existing verified contract by a checked logical transformation of captured inputs, the actual result and existing meta results into the sibling's meta results. This transformation never reruns the method and supplies no second runtime body. Independently attaching proof annotations to the same body for another contract is deferred until its source form and checking rules exist. A sibling does not require trust merely because it is a sibling.

Rust checks orphan rules and overlap for generated implementations. Ownership of a trait argument can permit an implementation even when neither the trait nor `Self` is local, so registration is not keyed only by the name of the trait and `Self`. Every certificate identifies the exact native implementation and its generic conditions. A cycle of certificates cannot justify itself.

An existing or foreign implementation can receive a checked certificate derived from an available verified contract. Independently instrumenting an existing body with additional proof annotations remains deferred. When no sufficient verified contract is available, an explicitly trusted adapter may state the correspondence and is listed in the trust report. Foreign ownership by itself is neither a proof nor a reason to require trust.

## Conditional evidence and native validity

**Owner decision, 28 November 2026:** conditional evidence is supported for
method parameters and implementation parameters, including hand-written
implementations. This extends the earlier conditional-derive case. One native
implementation serves all eligible native callers; stronger bounds determine
when its additional certificates are available, never which runtime body runs.

For example, a `Reader` method accepts `S: Source`, while its `SmallReader`
refinement offers a stronger result under `S: SmallSource`. At implementation
level, `Wrapper<T>` may implement ordinary Rust `PartialEq` when
`T: std::PartialEq`, with certification of that same implementation available
when `T` also has the required Locus comparison evidence. The checking skeleton
may have stronger bounds; the generated Rust implementation must retain the
base bounds. The exact source spelling of implementation-level certificate
conditions remains part of reconciliation, not an extra runtime implementation.

The permanent rule has two checks:

1. **Native validity:** check the body under the original native bounds. Every
   runtime precondition, invariant-bearing construction, resource obligation
   and proof-dependent runtime path must be justified there. Unconditional
   verified helper contracts and ordinary control-flow facts remain available.
2. **Refined guarantees:** under the applicable stronger bounds, prove the
   additional results. Each exposed ancestor's contract is established under
   its own assumptions; success under the strongest assumptions does not prove
   a weaker interface's guarantee. Conditional facts cannot rescue a failed
   native obligation.

The refined check can reuse facts established by native checking at the
corresponding program point, with the same scope, captured versions and framing.
This includes ordinary loop invariants. It does not retain invalidated facts or
assume downstream results before their dependencies are established. There is
no need to prove a native runtime obligation again with stronger assumptions.
Free functions keep their declared bounds: a function genuinely requiring
`SmallSource` has no invented `Source` view.

### First milestone

This is the previously adopted restricted milestone. The owner has also adopted
the context-selection policy for its extension below; that extension has not
been implemented or migrated into the normative rules.

Refinement-only proof annotations are initially limited to meta results.
Conditional call facts enter the refined context anonymously. For a call whose
native view has no `small` result, the following distinction applies:

```locus
// Inside a refined method that also serves a weaker Source interface:
let n = source.read();
n # { small: _ }                    // supported: refined result proof

// Initial limitation: not a binding available in the native view.
let n # { small: p } = source.read();
```

The second form is not supported in the first milestone. This is a restriction
on explicit bindings of conditional meta entries, not a soundness requirement
that proof names can never be supported. Unconditional meta entries can still
be named. Refined-only logical witnesses, local proof bindings and loop
annotations need the follow-up's context-aware elaboration. A diagnostic names
the weaker view and explains that its contract has no such entry.

The native and refined typing skeletons must resolve runtime operations to the
same implementations with corresponding substitutions and adjustments. The
initial lowering compares resolutions and rejects a mismatch, requesting source
qualification. Logical stubs have no method receivers. Automatically resolving
then rewriting qualified calls is a separate compiler design, not assumed by
textual lowering. Public Rust marker implementations are not certificates;
checked registration remains necessary.

### Conditional annotation context selection

**Owner decision, 29 November 2026:** adopt the following extension, closing
[annotation selection](../issues/conditional-refinement-annotation-selection.md).
A checking context is an interface and its existing evidence conditions, not
a model/view observation and not a runtime branch on a trait bound.

1. **Call results.** A named conditional meta result inherits the context of
   the statically selected contract that supplies it. The runtime result and
   call remain in every exposed runtime view, and the call executes once.
2. **Authored annotations.** Select the least demanding available context that
   supports the annotation's resolved type and initializer dependencies. These
   include implicit model captures, required trait evidence and dependencies
   propagated through logical lemma applications. Type well-formedness alone
   is insufficient. A proof hole does not select its context by being solvable.
3. **Native default.** With no conditional dependencies, check the annotation
   natively. If its proof fails there, report the failure and suggest explicit
   selection where applicable; never retry it under stronger assumptions.
4. **Explicit selection.** A bounds-based marker selects an existing context.
   Match using ordinary trait implication and normalization, including
   supertraits and aliases, rather than textual equality or arbitrary logical
   proof search. Do not invent assumptions or synthesize a combined context
   from independently offered certificates. Incomparable resolutions require
   qualification or explicit selection; availability in several stronger
   contexts alone is not ambiguity.
5. **Mutable proofs.** Fix a mutable proof variable's context at its declaration,
   alongside its existing proposition template. Later assignments cannot
   reclassify it. A native declaration assigned conditional evidence gets a
   diagnostic suggesting that the declaration be explicitly marked.

For example, in one implementation with native S:Source and refined
S:SmallSource contexts:

```locus
let n # { small: p } = source.read();  // p is conditional; n is native too
let q: @(n < 11) = widen(p);          // inherits p's context through the lemma
let r: @(n < 10) = _;                // native default; no stronger-view retry

// Illustrative marker spelling; selects an existing context only.
#[in_view(S: SmallSource)]
let s: @(n < 10) = _;
```

The source marker should support the relevant where-predicate forms, including
associated-type bounds. Its exact grammar and source elaboration remain in
[conditional-refinement-elaboration](../issues/conditional-refinement-elaboration.md).
No separately declared context name is required by the chosen direction.

Conditional evidence may support erased lemmas, logical witnesses, assertions
and loop invariants in its context. Every proof-dependent runtime operation
must be justified in every checking context in which it is exposed. In a
shared native/refined body, conditional p cannot alone supply the proof argument
to runtime use_small(n,p), or establish a SmallNumber proof field required by
the native interface. The calls are allowed if their obligations are established
natively; a function whose own declared bounds already include SmallSource may
also pass p normally. Purity of a runtime callee or erasure of a proof argument
does not waive the obligation.

Native facts remain reusable in stronger checks at matching program points.
Branch scope, captured versions, invalidation, pending-final restrictions and
the fixed proof templates still apply. Check invariant initialization, every
back edge including continue, and exit facts in the selected context. Each
exposed ancestor still owes its guarantee under its own assumptions. All checks
retain the same runtime calls, adjustments, control flow and ownership behavior;
runtime calls producing erased results and non-Copy permissions are not erased
as proof annotations. Applicable conditional object invariants still require
preservation on every mutation path, including calls through a base interface.

Context selection and elaboration must cooperate: do not require Snap<T> or an
implicit model capture to elaborate natively before finding the supported
conditional context. Dependency collection or candidate-context elaboration
must finish context selection before proof search, without changing the chosen
runtime implementation. The complete algorithm is a validation gate.

### Required implementation and acceptance workload

[Refinement-only annotation work](../issues/conditional-refinement-annotations.md)
remains open. This policy is not compiler acceptance or a completed RFC/spec
migration. The ordered workload is:

1. Named conditional results and propagation through lemmas; native-default
   failure, explicit selection, incomparable contexts and fixed-context mutable
   proofs. Reject conditional evidence used alone by a native runtime call or
   sealed construction, and retain the corresponding stronger-bound successes.
2. Extend from another Vec's concrete IntoIter. Supply and validate its actual
   next contract: Some removes the first remaining element and relates it to
   the result; None establishes an empty remainder. Prove the real loop's full
   contents equation. Concrete iteration is not automatically understood.
3. **Iterative** linked-list hashing, with the invariant relating current state
   and remaining nodes to the original trace. Verify initialization, preservation,
   continue and exits. Recursive hashing or a whole-traversal helper's assumed
   contract does not exercise this milestone. Proved sequence lemmas are allowed.
4. Generic extend once the refined iterator/traversal specification exists.
   Define the produced input sequence instead of assuming every IntoIterator
   already has one. Mutable iterator/enumerate/zip proofs additionally depend on
   their separate loan-resolution and adapter contracts.

The [open hashing example](../litmus/conditional-refinement/linked-list-hash.open.lc)
retains its unresolved source/elaboration question; its outcome is not decided
merely because context selection is settled.

These decisions change no snapshot policy or trust entry. In particular, they
do not by themselves settle the separate I04 state-effect versus exact-emission
contract choice. RFC/specification reconciliation and actual Locus checking
remain necessary; the Rust spike validates selected encoding shapes only.

## Logical relations and standard traits

Logical-only traits remain ordinary named traits. User-defined implementations for logical types contain only logical members; language-provided marker implementations retain their existing exceptions. `===` is non-overridable logical sameness. Logical `==` selects the domain type's `PartialEquiv` implementation. `PartialEquiv<Domain = Self>` and `Equiv<Domain = Self>` also serve as mathematical collection policies; a policy does not redirect the domain type's global `==`.

A runtime comparison refinement specifies how the result of the actual Rust comparison relates to a chosen logical relation over observations. The owner-approved [borrowed lookup and equality policy design](borrowed-lookup.md) fixes the homogeneous interface: `PartialEq::equiv` with symmetry/transitivity on all snapshots, `Eq` adding reflexivity of the same relation, and the ordinary logical policy `EqOf<T>` delegating to that designated certificate. The relation can delegate to another library policy; it is not automatically the canonical equality of `Snap<Self>`. Heterogeneous comparison must state the required relationships between operand types rather than treating a policy's domain parameter as Rust's `Rhs` parameter.

| Runtime interface | Logical guarantee |
|---|---|
| Equality and ordering | Result agrees with the selected logical relation or comparison, with the applicable laws. Overridden companion methods such as `ne` need their own established contracts; a default is not assumed when an override exists. |
| Clone | Preserves the explicitly selected model or content observer. Whole-snapshot preservation is an optional stronger guarantee. |
| Hash | Certifies the actual emitted trace. `EquivHash` separately proves that the selected equivalence gives equal traces. Hash specification does not require adopting equality. |
| Conversions and operators | State the result's relationship to captured inputs; no determinism is assumed beyond the contract. |
| Indexing, dereference and iteration | State returned-value and loan relationships where the existing borrow semantics can express them. |
| Read and write | State relations about normal results and affected state, without adding a runtime argument or return component. |

Hashing retains the write-only sink and designated-adapter architecture: unrestricted native `Hasher` implementations, shared logical events, actual emission correspondence, and the established failure restrictions. Builders and standard leaf adapters remain explicit trust entries; heterogeneous lookup, batching and user-defined checked hashers retain their separate requirements.

The integration with refinement is open. The runtime signature remains `fn hash<H: Hasher>(&self, state: &mut H)`: it cannot replace `state` with a sink. The library/compiler protocol must specify how a body obtains a controlled sink over `state`, how the resulting trace is connected to that invocation, and how its meta result certifies the actual writes. A log maintained by defined call semantics is a possible design requiring its own event and framing rules; it is distinct from a freely assignable ghost log. No log-maintenance mechanism or sink-construction API is established by this document.

A model-preserving clone contract uses `===` on models. It need not preserve allocation identity, capacity, representation, or runtime `PartialEq`. Logical policies, snapshot construction and the choice of default capture remain governed by their own specifications; meta results do not choose a new capture policy.

Borrowed lookup uses a refinement of the actual `Borrow<Q>` method plus separate
`BorrowEquiv`, `BorrowHash` and `BorrowOrd` laws. Standard-shaped runtime maps
use `EqOf<K>`; query policy `EqOf<Q>` comes from the query's designated comparison.
Hash lookup needs borrowed equivalence and hash compatibility. Tree lookup needs
full borrowed order compatibility, deriving equivalence through the certified
order/equality bridges. Logical `Map`/`Set` retain their existing policy choice.
The optional lawful-extension helper, all-snapshots laws, certificate inventory,
key stability boundary and first identity-certificate test are in the
[canonical borrowing note](borrowed-lookup.md). The old separate verified
borrowing method and forwarding provider are superseded by this direction.

Certified collection operations also use the approved
[StableSnapshot property](stable-snapshots.md) for keys, query types and builders
where needed. These logical prerequisites do not strengthen the native
projection or the runtime container declaration. Structural derivation and
collection framing remain implementation obligations. The later model-default
direction is tracked in the [capture reconciliation](../issues/model-capture-and-trait-observations.md);
this note's snapshot contracts do not resolve that mismatch.

## Files and derived implementations

Locus files import the library's refinements under familiar names. Rust files retain Rust's prelude and runtime meaning. An explicit ordinary Rust trait bound requests only that ordinary interface. A refinement bound requests its checked evidence. Runtime operators and calls always execute the implementation Rust resolves.

A builtin derive can supply refinement evidence when the required field evidence is available and the generated implementation is verified. For a generic type, the native implementation may exist under ordinary Rust bounds while its certificate exists only under stronger logical bounds. The same conditional-evidence mechanism applies to hand-written implementations under the native-validity rule above. There is still one native implementation. This is explicit verification of a native projection, not silently weakening the requirements of an arbitrary verified body to widen its export.

Recursive derives must satisfy the existing logical termination and evidence rules. Private fields are not made public by deriving; clients use exported logical interfaces and laws within their visibility rules. Running a verified method inside ordinary Rust does not verify the surrounding Rust algorithm or supply a contract for a standard collection; those still require their own specification.

A Rust file inside a Locus build remains subject to the unverified-code boundary. It cannot access erased proof markers or invariant-bearing internals merely because ordinary Rust module privacy would allow that access.

## Export to ordinary Rust

In a Locus build, verified clients use the full contracts and evidence. In Rust export mode, external clients receive an interface safe to use without Locus. `pub(locus)` items are available to Locus clients and inaccessible to external Rust clients; a public re-export cannot bypass that restriction.

| Export rule | Consequence |
|---|---|
| No exposed logical inputs | Proof parameters, logical parameters and containers exposing such data remain Locus-only. |
| No exposed logical ordinary results | An ordinary result cannot expose a proof, logical value or container of them. |
| Meta results may be discarded | An otherwise eligible function exports its ordinary Rust signature. Its callers receive no meta evidence. |
| Sealed types may cross | Rust may hold, move, store, drop and use eligible methods of a sealed value. Proof fields and fields their propositions constrain remain inaccessible. |
| No required Locus bounds in public exports | Generic functions and implementations whose runtime validity requires refinement, law, Snapshot or View evidence remain Locus-only. A separately checked native projection of a conditional implementation may export under its original Rust bounds; its certificate does not export. No bound is silently weakened. |
| Refinement evidence stays in Locus | Rust receives eligible native implementations, not publicly implementable certificates or proof constructors. |
| Callback obligations remain protected | An eligible output-only meta contract can be forgotten for an ordinary runtime callback view. An arbitrary Rust callback cannot be treated as satisfying it. |

For example, a concrete verified `len` can export as `fn len(&self) -> usize` after discarding its meta results. A function accepting `p: @(n > 0)` cannot export that parameter as `Proof`. A generic function requiring the refined `PartialEq` remains `pub(locus)`; a concrete function using an already checked implementation can export when its own interface qualifies.

These rules apply transitively through reachable fields, enums, associated types, function values and other exposed interfaces. Sealed constructors and mutation paths must preserve invariants; ordinary Rust cannot replace evidence independently of the values it describes. Existing restricted shared-loan exceptions and the stricter foreign-code boundary remain in force. No public `Proof::assume` or unsafe refinement marker trait is required by this export design.

## Contract projection and implementation gates

Forgetting a contract preserves the runtime operation and its inputs. It can discard extra outputs only when the remaining logical types and propositions remain well scoped. Ignoring a witness's source name retains its hidden binding; deleting it from a function contract requires dropping its dependents or explicitly retaining or packaging the witness. Rust variance alone does not justify dependent contract subtyping.

The initial supported projections are refinement to an ancestor and forgetting an eligible meta result for a plain runtime view. General subtyping through callbacks, mutable containers and arbitrary dependent result records is deferred. Trait objects with logical refinement evidence are deferred until their hidden implementation, snapshot and certificate representation is established; Rust upcasting alone does not establish it. Existing Rust dyn-compatibility requirements still apply.

The remaining implementation gates are the encoding and registration syntax for certificates derived from existing contracts; cross-crate evidence identity and conditional implementations; complete source lookup for contract views; elaboration of dependent named and positional results and their assignment to mutable locals; and obligations on exits introduced by `?` and macros. Independently proving an additional sibling contract from an existing body requires a separate source form and checking rules. Hash sink acquisition, invocation trace identity and the native method's meta contract are open integration work. Meta results on logic functions, combined implementation blocks for a trait and its logical supertraits, and protocols beyond the existing returned-loan rules remain outside the initial scope. None of these gates authorizes dropping a proof obligation or assuming a missing certificate.
