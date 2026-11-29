# Capture ergonomics workload

Fourteen paired Locus workloads compare **model-default capture** with
**snapshot-default capture plus postfix `#` for models**. Both use the same
model-grounded traits, runtime algorithms and intended guarantees. These are
candidate source files for design review, not accepted litmus outcomes. No Locus
compiler, type checker or kernel has checked them.

- [Report and recommendation](REPORT.md).
- [Complete annotated source pairs](PROGRAMS.md).
- [Model-default future crate](model-default/src/lib.lc).
- [Snapshot-default future crate](snapshot-default/src/lib.lc).
- [Adversarial source cases](adversarial.open.lc).
- [Executable Rust and finite counterexample probes](../../spikes/capture-ergonomics/README.md).
- [Settled decision and remaining implementation work](../../issues/capture-default-ergonomics.md).

## Subsequent owner decision

The owner selected [model-default capture](../../design/model-capture.md), then
approved explicit `snap!`/`model!`, closed snapshots and bounded integer snapshot
carriers. The original workloads, assumptions and measurements below remain
historical evidence. In particular, they used Nat/Int snapshots and did not
measure the newly chosen named operations and conversions on NatN/IntN.
[Migration remains open](../../issues/model-capture-and-trait-observations.md);
the default choice itself is settled.

## Fixed assumptions of the original study

The baseline is commit `6cf4ed9` on PR 27. Later conversation supplies the two
capture hypotheses and model-grounded trait direction; the current normative
documents have not been reconciled to them. This workload changes no spec rule,
RFC status, trusted declaration or decided litmus example.

1. `Model: Snapshot` has `type Output: Logical` and a pure total
   `logic fn model(s: Snap<Self>) -> Self::Output`. `ModelOf<T>` denotes that
   output. A model is declared/derived explicitly; neither option has fallback.
2. Model-default captures a runtime place to its model. Snapshot-default
   captures it to its snapshot, with `x#` requesting its model. Logical values
   are used as themselves, not implicitly remodeled.
3. Ordinary logical field access happens **after capture**. Explicit
   `snap(p.field)` instead selects the runtime field place before capturing it.
   This is a deliberate hypothesis from the owner's latest discussion, not the
   older field-place rule currently in the spec.
4. Runtime comparison certificates agree with the model type's logical `==` and
   ordering. `===` denotes non-overridable sameness. `Clone` preserves models by
   `===`. Hash traces belong to runtime types and take their models. The hasher's
   model is its chosen abstract state in both versions; a precise implementation
   may additionally use snapshot contracts.
5. `Model` is implied by the relevant certified trait, not added to the native
   Rust trait. Ordinary Rust `PartialEq`/`Clone` remain usable without a model.
   Neither `Vec<T>` nor `HashMap<K,V,S>` has observation bounds on its declaration.
6. Borrow projections, permissions and `StableSnapshot` remain snapshot-level.
   Stability and law requirements appear on certified operations. The map's
   logical key policy is the key model's `Equiv`, not an accidental `Same` default.
7. Models for the primitive values used here are their snapshots (`Nat` for
   unsigned integers, `Bool` for bool). The standard `Ordering` adapter has an
   identity logical representation. Wrapping runtime arithmetic is unchanged;
   mathematical arithmetic in logical code remains mathematical.
8. The tuple and Option model constructors lift their fields' models. Compound
   logical equality lifts component equality where available. A model derive
   generates a field-wise logical record, not all relation/certificate derives.
9. Capture still requires an available place and the ordinary permission/frame
   conditions. `final!` remains a loan-indexed proof-only term; converting its
   typed future snapshot to a model does not read future memory.
10. Meta results still use spaced ` # {...}`/` # (...)`. A model postfix is
    considered in a logical expression; the meta separator belongs to the
    runtime return/signature/pattern grammar. This is a parsing proposal, not a
    claim that Rust already accepts the compact spelling.

`x#` is exercised on runtime bindings, reference bindings and `final!(r)`.
Applying it to an arbitrary stored snapshot, a compound field expression or a
general logical expression remains an explicit design question. The examples do
not silently invert a non-injective snapshot family or implement Model for every
logical type. Use `T::model(s)` when the source type must be stated.

## Workload inventory

| Case | Actual source work | Main pressure |
|---|---|---|
| C01 | Clone twice, return both and preserve their models | Generic trait bounds, tuple model |
| C02 | Compare and branch; save logical observations | Operator alignment, refactoring |
| C03 | Return a maximum by reference | Ordering laws and chosen value |
| C04 | Implement Packet hashing with two writes | Conditional certificates, meta/postfix nesting |
| C05 | Push without growing | Content and capacity in one contract |
| C06 | Pop then restore | Branching mutation, anonymous facts |
| C07 | Filter even numbers with a loop | Frozen input and mutable invariant |
| C08 | Binary-search lower bound | Quantified invariants and proof transport |
| C09 | Map replacement with logical readback | Key equivalence, model observation |
| C10 | Borrowed string lookup and generic projection | Models plus snapshot-level Borrow |
| C11 | Swap and permission-slot take/put | Generic payload with Snapshot but no Model |
| C12 | Native buffer's mutable element loan | Representation, final terms, invariant restoration |
| C13 | Observe one field; read a cache with a Cell | Missing whole-object evidence, barriers |
| C14 | Save a snapshot, later abstract it and clone | Explicit origin and logical locals |

These are fourteen workload modules, not fourteen fully verified applications.
There are concrete function bodies, two loops, one conditional trait
implementation and the prior mutable-loan pattern. C01/C02/C03/C10/C11/C13/C14
exercise small compositions, intentionally. There is no full hasher, Vec or map
implementation here: those are library dependencies, not invented proof results.

## Open proof and library dependencies

`support.lc` is an **interface inventory**, not implementations or trusted
axioms. Its bodyless declarations are obligations for an eventual library.
Completing the crates requires the actual imports and certificates, full trait
method inventories and these proof steps:

- Seq operations and proofs: prefix/take, push/pop reconstruction, filtered
  prefix, indexing and updates. The logical recursive `even_values` and `run`
  bodies are written, but not termination-checked.
- Order laws: explicitly invoke reflexivity/reversal and widen the binary
  search intervals. The search's quantified invariant requires explicit
  rewriting after assignments; `_` is not claimed to solve it.
- Model/derive certificates and structural capture equations, including tuples,
  Option, shared references, String/str, primitive and Ordering adapters.
- Vec's no-growth capacity contract. Contents alone cannot justify C05.
- Hash correspondence for actual standard methods, not merely the existence of
  a logical trace. Exact standard method/default/slice inventories are omitted.
- Map insert/get with its correct equivalence policy, EquivHash, stable builder,
  and the borrowed-lookup certificates. Representative-key APIs need a stronger
  observer than this abstract Map.
- Permission-slot and Region contracts, `mem::swap`, prefix preservation and
  the compiler's invariant-preserving acquisition implementation. C12 retains
  an internal `T: Snapshot` declaration bound to isolate capture ergonomics;
  it does not decide conditional proof-field storage for public containers.
- Proof scope/transport at joins and loan ends, and parser/typing support for
  the candidate capture forms. C04 uses only result-level conditional evidence;
  C07/C08 are standalone verified functions with their full bounds available.

All `_` terms are unchecked obligations. Some will need additional lemma calls
or rewrites. No acceptance grades are assigned. Failure to implement one of
these library interfaces would affect both candidate sources and might change
the ergonomic assessment; that limitation is part of this study.

## Reproduction and pairing

The `.lc.in` templates mark only observation choice:

- `{{M|x}}`: `x` versus `x#`.
- `{{S|x}}`: `snap(x)` versus `x`.
- `{{P|p.field}}`: explicit `snap(p.field)` in both.

Primitive identity captures and already-logical variables need no marker. Some
explicit snapshots intentionally remain in both versions to demonstrate partial
capture or save a representation. The renderer measures these marked sites,
not every token that could be called a capture. It holds runtime bodies and
contract intent fixed; it is not a proof that the two elaborations are equal.

```sh
python3 studies/capture-ergonomics/render.py
python3 studies/capture-ergonomics/render.py --check
python3 studies/check_layout.py
python3 spikes/capture-ergonomics/run.py --rustc /path/to/rustc
```

Both subdirectories contain future Cargo crate manifests pointing at `.lc`
library roots. Ordinary Cargo/rustc cannot compile them. The workload imports
no executable code from `spikes/`. The Rust mirrors and Python counterexamples
are independently runnable probes, not implementations used by these modules.
