# Capture ergonomics: paired-program study

**Original study: 28 November 2026 · exploratory, no decision adopted by the study**

**Subsequent owner decision:** [model-default capture was selected](../../design/model-capture.md).
The approved design also introduces closed bounded integer snapshots and
`snap!`/`model!`; the original source, measurements and assessment below remain
unchanged historical evidence. Their Nat/Int snapshot assumption does not test
or measure that later bounded-snapshot API. Normative reconciliation and actual
Locus checking remain outstanding.

## Judgment

I lean toward **model-default capture, with explicit `snap` for representation**
as Locus's public default. Writing the examples strengthened that preference
slightly. It is not a large win, and the permission-library examples favor the
other option. Snapshot-default plus `#` is workable if making abstraction visible
at every runtime-to-logical boundary is the priority.

The decisive point is not character count. In this design the public comparison,
clone and collection contracts already speak about models. Making ordinary
capture select those same observations gives the most common contracts and
their logical locals one consistent meaning. Snapshot-default does not remove
their Model requirements; it adds an explicit projection at each boundary.

The strongest case for snapshot-default is also concrete: low-level proofs can
name a generic representation directly, and a reader can immediately see when
abstraction is requested. C11/C12 are cleaner in that style. Model-default pays
for this with repeated `snap`, and an implementation author must keep runtime
field access separate from model-field access.

This is an author's assessment after writing fourteen paired workload modules,
not a user study or a mechanically validated Locus implementation. The confidence
is sufficient to state a preference, not to claim either default is proven best.

## What was built and actually checked

- Fourteen annotated workload modules in each of two future Locus crates,
  plus paired support-interface inventories. The bodies include clone
  composition, branching comparisons, a maximum, a two-write Hash impl,
  bounded push, pop/restore, filtering, binary search, map replacement, borrowed
  lookup, permission-slot operations and native mutable acquisition.
- A [complete source comparison](PROGRAMS.md) generated from observation-marked
  templates. Only capture expressions differ. This controls the comparison;
  it does not check that either source elaborates as intended.
- **Ten Rust encoding probes**, including deliberate rejections.
- **Twenty lexer probes**, ten forms in editions 2021 and 2024.
- **Eleven finite semantic examples**, including counterexamples to claims
  that a missing model marker always causes a type error or stronger obligation.

The recorded Rust run is **30/30 expectations matched**, on rustc 1.100.0
(0ef1bc386 2026-11-09); all eleven finite examples passed. The
[logs](../../spikes/capture-ergonomics/results/summary.json) preserve the exact
results. **No Locus source was parsed, type checked or kernel checked.** Source
holes and bodyless support declarations remain obligations, listed in the
[README](README.md#open-proof-and-library-dependencies). Rust tests do not grade
the Locus programs as accepted.

## Where the ergonomics differ

| Workload | Assessment from writing it | Qualification |
|---|---|---|
| Clone, comparisons, maximum (C01–C03) | Model-default is clearer | Same certified trait bounds in both |
| Hash composition (C04) | Slight model-default preference | Snapshot style visibly marks all state/model boundaries |
| Content plus capacity (C05) | Snapshot style is shorter; both readable | Model-default makes the exceptional representation observer explicit |
| Pop/restore, filter, binary search (C06–C08) | Model-default at the signature; small body difference | Frozen logical input is identical in both styles |
| Map client (C09) | Model-default avoids repeated projections | Correct equivalence policy matters more than spelling |
| Borrowed lookup (C10) | Split: lookup favors models, raw projection favors snapshots | These contracts intentionally use different observations |
| Swap, permission slot, native loan (C11–C12) | Snapshot-default wins | This is the strongest objection to model-default |
| Unsupported callback field (C13) | Neither default avoids explicit field capture | Field-after-capture was held constant |
| Saved snapshot then model (C14) | Both need explicit source type | Postfix `#` cannot generally infer it from the snapshot alone |

For example, the same push contract reads:

```locus
// Model-default.
fn push_without_growing<T: Model>(v: &mut Vec<T>, x: T,
    space: @(v.len() < Vec::<T>::capacity(snap(v)))) # {
    contents: @(final!(v) === v.push(x)),
    capacity: @(Vec::<T>::capacity(snap(final!(v))) === Vec::<T>::capacity(snap(v))),
};

// Snapshot-default, same traits and same guarantee.
fn push_without_growing<T: Model>(v: &mut Vec<T>, x: T,
    space: @(v#.len() < Vec::<T>::capacity(v))) # {
    contents: @(final!(v)# === v#.push(x#)),
    capacity: @(Vec::<T>::capacity(final!(v)) === Vec::<T>::capacity(v)),
};
```

Here the unmarked `v.push(x)` inside the first proposition is a pure Seq operation
on captured models, not the execution of the runtime Vec method. That distinction
must be taught; it is already inherent in having logical versus runtime code.
The second version makes the conversion visible. Both are defensible readings.

The inverse example is a representation helper:

```locus
// Model-default: no Model bound is needed because each capture is explicit.
fn exchange<T: Snapshot>(a: &mut T, b: &mut T) # {
    left: @(snap(final!(a)) === snap(b)),
    right: @(snap(final!(b)) === snap(a)),
};

// Snapshot-default.
fn exchange<T: Snapshot>(a: &mut T, b: &mut T) # {
    left: @(final!(a) === b),
    right: @(final!(b) === a),
};
```

These are signature excerpts; full bodies and comments are in PROGRAMS.md.

### Counts, without turning them into a score

Excluding the shared support inventory, templates contain **58 model observation
sites, 24 default-sensitive snapshot sites and 2 marked explicit partial-field
sites**. Primitive identity captures, logical locals and unchanged explicit
snapshots are not counted. See [metrics.json](metrics.json).

At those sites, model-default adds 24 `snap(...)` forms (144 characters), while
snapshot-default adds 58 postfix markers (58 characters). That makes the latter
shorter by this deliberately narrow measure. It does not settle readability:
18 of the 24 snapshot sites occur in just the two representation modules, while
the model sites are spread through client interfaces. The corpus composition
strongly affects any aggregate result.

Inside loops the difference shrinks after freezing the input once:

```locus
let input = logic! { xs };   // model-default
let input = logic! { xs# };  // snapshot-default
// Afterwards, input.take(i), input.at(j, p), etc. are identical.
```

This is an ordinary ghost binding, not a new mode or implicit contextual coercion.
Runtime `let input = xs` is not a substitute: it copies/moves the Rust value.

## Findings that change the design discussion

### 1. Model-bound proliferation is substantially independent of the default

If certified PartialEq relates runtime equality to model equality, that
certificate requires a model in **both** candidates. Clone's model preservation
does too. A user can normally write `T: PartialEq` or `T: Clone`; the refinement
implies Model. The native trait and native collection declaration remain weak.

Conversely, C11/C12 require Snapshot but no Model under **either** default. The
cost of model-default is explicit `snap` expressions, not a forced Model bound.
There is a genuine difference for incidental observation in generic code:
unqualified capture under model-default asks for Model, while snapshot-default
asks only for Snapshot. The programmer can express either observation explicitly.

The Rust `conditional_bounds`, `snapshot_only` and `missing_model` probes test
these encoding distinctions. They do not implement refinement selection.

There is also a cheap improvement worth keeping whichever default wins:

```rust
trait Model { type M; }
// This encoding makes a generic caller repeat the associated bound:
trait Certified: Model where Self::M: PartialEq {}

// In a separate probe, this spelling makes the evidence available from T: Certified:
trait Certified: Model<M: PartialEq> {}
```

The first generic helper fails with E0277/E0369; the second compiles and runs.
The candidate Locus support interfaces use the associated-type supertrait form
to avoid redundant `where ModelOf<T>: PartialEquiv` clauses. This is a tested
simple encoding, not a blanket result about all projected/generic trait evidence.

### 2. Context separates the two roles of `#`; it does not solve Rust lexing

The user is right that the Locus grammar can distinguish postfix model projection
inside a logical expression from a runtime meta-result separator. Nevertheless,
Rust's lexer gets there first in RFC 0001's initial `locus!` stage.

`x#`, `x#.len()`, `x#[i]` and `p.field#` fail even in a token-discarding macro,
in both editions tested. `r#` can trigger raw-string lexing. `x #.len()`,
`(x)#.len()` and `final!(x)#` reach the macro. These are lexical observations,
not evidence that a Locus parser has accepted the expression.

Thus compact postfix `#` needs a Locus source lexer/preparser before rustc, or
the macro stage needs a spaced/parenthesized spelling. Neither requires changing
the chosen symbol. A formatter cannot fix a token stream rustc already rejected.
The final grammar also needs precedence and the runtime-to-logical switch inside
meta groups specified. I would not let this tooling constraint alone choose the
semantic default, but it is a real first-milestone cost.

### 3. Missing a model marker is not always harmless

Suppose snapshots include `(contents, capacity)` and the model keeps contents.
Two values have the same contents and different capacities.

- `a# === b#` is true, while `a === b` is false: in a positive requirement the
  missing marker strengthens it, as Claude observed.
- `!(a# === b#)` is false, while `!(a === b)` is true. The mistake can now make
  a function's claim easier to prove.
- `(a# === b#) ==> P` can be false while `(a === b) ==> P` is vacuously true.

Giving generated record snapshots no logical `==` does not catch every slip
either. A normalized fraction can have raw fields `2/4` and model fields `1/2`.
Both `a.numerator == b.numerator` and `a#.numerator == b#.numerator` compare Nat
values; their results can differ. The primitive-identity-model rule does not
prevent this because the parent model transforms the field.

These are specification mistakes, not verifier unsoundness. Model-default has
the symmetric danger when a representation property accidentally omits `snap`.
My preference is to put the explicit escape on representation details for public
contracts. An observation/type display and warnings about public representation
equality would help either design; neither can infer all user intent.

### 4. Explicit model conversion needs an originating type

After `let old = snap(x)`, `old` is a logical value. If `Snap<u8>` and `Snap<u32>`
are both Nat, its type cannot identify which runtime Model implementation to use.
Even identical model result types do not make Rust infer the origin. The failed
probe reports E0283; `project::<u8>(old)` works.

The robust long form is `T::model(old)`. A postfix on an available runtime place
can retain T before capture; a postfix on `final!(r)` can use the typed loan
token. Arbitrary saved snapshots need an explicit origin or a separately typed
observation wrapper. A universal provenance-sensitive interpretation of `Nat#`
would undermine ordinary logical substitution/refactoring and is not proposed.

This is a scope rule for `#`, not a reason to ban the short form. Model-default
also needs the long form when an author deliberately saves a snapshot first.

### 5. Field-after-capture has a cost under both defaults

For `Envelope<F> { callback: F, count: u32 }`, unqualified logical `e.count`
first captures `e` under the chosen hypothesis. If F lacks the relevant capture
evidence, the whole capture fails. `snap(e.count)` can still observe the supported
field. C13 and the field/whole Rust probes exhibit the distinction.

The same issue appears while part of an aggregate is moved or mutably lent.
Neither default permits a fresh whole-parent capture then. C12 freezes evidence
and the length before taking the loan. The source must not gain implicit field
access exceptions merely to make one side of the comparison prettier.

`p#.field` versus `p.field#` still needs an explicit operand rule: model of the
parent followed by projection need not equal model of the raw field. The paired
workload avoids assuming the disputed equivalence.

### 6. The proof bottlenecks are essentially identical

The hard steps were Seq lemmas, branch/loop proof transport, valid borrowed-map
policies and mutable-loan invariant restoration. Changing capture spelling did
not supply any missing law. In particular, C08 leaves the quantified rewrite
after each binary-search assignment explicitly open; treating the quantifier as
an arithmetic atom cannot discharge it.

Neither candidate changes:

- IEEE equality being non-reflexive at NaN while sameness remains reflexive.
- The need to lift Seq/tuple/Option equivalence from their elements.
- The distinction between equivalent map keys and identical representatives.
- Snapshot adequacy, barrier restrictions, stability and key-mutation protocols.
- Model-preserving clone being insufficient to transport arbitrary
  representation-dependent proof fields.
- The conditional-refinement milestone's limits on refined-only annotations.

These should not be charged to either capture default or quietly solved by a
different set of support contracts on one side.

## Recommended next decision

I would choose model-default, **without fallback**, while retaining `snap(place)`
and `T::model(saved_snapshot)` as ordinary explicit forms. Keep Model requirements
on certificates/operations that use them, with inherited bounds supplying the
common evidence. Keep native collection declarations unrestricted.

For representation-heavy code, freeze snapshots once and factor repeated
relations into logical helpers over `Snap<T>`. This reduces wrapping in bodies
without introducing a module-wide capture mode or expected-type-directed choice.
Some signature verbosity remains; C12 honestly shows that cost.

If the owner instead values visible abstraction boundaries more highly, choose
snapshot-default plus `#`. The study found no semantic blocker to that design.
Before implementing it, settle macro-stage spacing, postfix operands/final terms,
and stored-snapshot conversion. Keep the negative/projection counterexamples as
tests for diagnostics and documentation rather than claiming omissions are safe.

The next useful implementation experiment is to elaborate C02, C05 and C12
through one real capture/type pipeline. They cover comparison alignment, mixed
content/representation and a live loan. Another round of syntax-only rewrites
would add less evidence than those three mechanically checked paths.
