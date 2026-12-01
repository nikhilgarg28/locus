# RFC 0005: Core terms

- **Status:** draft
- **Issue:** [proof-construction](../../issues/proof-construction.md), [runtime-semantics](../../issues/runtime-semantics.md)
- **Supersedes:** none. It restates rules of [RFC 0002](0002-logical-layer.md), [RFC 0003](0003-proof-construction.md), and [RFC 0004](0004-runtime-code.md), which are still being decided.

**Approved capture decision; reconciliation pending, 28 November 2026.**
The [canonical model-capture record](../model-capture.md) selects declared
models by default, explicit `snap!`/`model!`, closed snapshot types and
bounded integer snapshots. Explicit observation intrinsics and model-first projection need core-term reconciliation; loan identity and pending-final restrictions remain.
The older body below has not been fully migrated; this notice changes no
RFC status or decided example. The [reconciliation inventory](../../issues/model-capture-and-trait-observations.md)
tracks the coordinated rule/example migration.

## Summary

Every logical expression is translated to a term of a small core language before any rule about proofs applies, and the rules for equality, rewriting, inferred values, and evaluation are stated on those terms. The core makes explicit what source leaves implicit: which version of a place is meant, which explicit view calls are applied to a captured snapshot, that machine arithmetic wraps, and what a runtime condition evaluated to. This RFC also says what the context holds at each point of a function, when two propositions are the same, and what a proof may cite.

## Motivation

Two reviews of [PR #25](https://github.com/nikhilgarg28/locus/pull/25) found, between them, six programs that the rule text accepts and that prove something false, and about forty smaller gaps. Most have one cause: the rules of RFC 0003 and RFC 0004 speak of source text.

```rust prose accepted by the rules as RFC 0003 stated them
fn small_sum(a: u32, b: u32) -> Option<@(a + b < 10)> {
    if small: a + b < 10 { Some(small) } else { None }
}
```

In a release build `small_sum(u32::MAX, 5)` returns a proof. The program compared the wrapped sum, 4, and the proposition is about the true one. The rule said that `small` proves "`c`", and `c` means one thing as runtime code and another as a proposition.

```rust prose accepted by the rules as RFC 0003 stated them
logic fn x_of(o: Snap<Outer>) -> Nat { o.inner.x }

fn read(a: &Outer, b: &Outer, same: @(Outer::view(snap(a)) === Outer::view(snap(b)))) -> @(x_of(snap(a)) === x_of(snap(b))) {
    eq::congr(x_of, same)
}
```

The original counterexample used implicit model capture. RFC 0008 removes that implicit step: `a === b` now compares snapshots and can justify congruence on them. The rejected variant above explicitly compares views that forget `x`; equality of those views still cannot justify equality of snapshots.

A third gap is not an attack. RFC 0003 used "evaluation" for what `compute` does and for what a hole allows of a known proof, and never defined it. Its own examples need two different definitions, and RFC 0002's decision 49 had left the question of when two propositions are the same to it.

## Design

### Terms

| Core term | What it is |
|---|---|
| A value name, written `n₁` here | The snapshot of one version of a runtime place, of type `Snap<T>`. A variable: nothing replaces it by another term |
| An explicit `T::view(t)` call | An ordinary logical function application; never inserted by capture |
| `wrap` at a machine integer type | An integer brought into the type's range, exactly as the machine does |
| The value a borrow ends with | What `final!(r)` denotes, for one borrow |
| Literals, constructors, fields, `if`, `match`, logical closures, calls of logic functions, `forall`, `exists`, `===`, comparisons | As in RFC 0002. `<` and `>` are separate, and neither is defined from the other |
| `s.len()`, `s.get(i)`, `s.at(i, p)`, `s.update(i, v)`, `s[i]` | Sequences, [below](#sequences) |

A program never writes a value name. Diagnostics show one as the place and where it got that value, such as "`n`, after line 12".

### From source to core

1. **A place becomes the value name of its current version,** with its projections: `p.x` is `p₁.x`.
2. **A runtime place that logical code reads becomes that snapshot:** its capture ([RFC 0002](0002-logical-layer.md#snapshots-and-models)). An operand, a method's receiver, either side of `===`, and an argument are such reads. `snap(x)` is the value name itself.
3. **A logic function takes logical values only.** A runtime argument is captured as its snapshot, with or without explicit `snap(x)`. A view is applied only when called.

Thus `same: @(a === b)` proves `a₁ === b₁`; congruence on `x_of` is valid. A proof of `Outer::view(a₁) === Outer::view(b₁)` instead concerns different core terms. It cannot rewrite a bare snapshot field or satisfy congruence for a function expecting snapshots.

### Wrapping

For a machine integer type of `w` bits, with `M = 2^w`, `wrap` of an integer `x` is:

- unsigned: the Euclidean remainder of `x` by `M`;
- signed: the Euclidean remainder of `x + M/2` by `M`, less `M/2`.

The Euclidean remainder is never negative, which Locus's `%` is not: `%` truncates toward zero, as Rust's does. A program writes `wrap` as a logic function of the type, `u32::wrap(a + b)`.

- `a + b`, `a - b`, `a * b`, and `-a` in runtime code have the value `wrap` of the true result, at the operation's type.
- `x as U` between integer types has the value `wrap` of `x` at `U`. So `(-1i32) as u32` is 4294967295, and nothing follows about the sign of `x`.
- This definition is exact. What `linear` can do with it is a separate matter and is less: it knows that `wrap` gives a value in range, and that it changes nothing in range.

### The context

What Locus knows at a point is the proofs in scope there and the *context*: facts about value names. **Every fact has one source,** a rule of the runtime semantics, and is in the context only where execution has passed that source. No rule gives a fact because a proof asks for one. That these rules say what the program does is trusted (`trusted.obligations`), and is to be tested rule by rule against rustc.

| Source | What it gives |
|---|---|
| An understood operation, once it has returned | A value name for its result, the fact that this equals the operation's value over its operands' names, and the condition under which it returned. Operands are read in Rust's order of evaluation |
| A call, once it has returned | A value name for its result, and the proofs its signature returns |
| A condition | One `Bool` term. Where it held the term is a fact, and where it did not, its negation is |
| A write | A new value name for the place. For a field or an element, the value that holds it has a new name too, equal to the old value updated there |
| `for i in a..b` | `lo <= i && i < hi`, for the values `lo` and `hi` that the bounds had when the range was built |
| A join | For a place that some branch wrote, a new name equal to the `if` of the branches' values |
| The end of a mutable borrow | A new name for the place, equal to the value the borrow ended with |
| The top of a loop | A new name, and no fact, for each place the loop writes |

**A condition is what the program checked.** In `if small: a + b < 10`, the term is `u32::wrap(a + b) < 10`, so that is what `small` proves, and `Some(small)` is rejected where an `@(a + b < 10)` is expected. A condition with a call in it can be named too: the call's result has a value name, and the proof says that this one result was `true`. It says nothing about another call.

**A join keeps values and drops one-sided facts.**

```rust
fn clamp(mut n: u32) -> (out: u32, @(out <= 100)) {
    if n > 100 {
        n = 100;
    }
    (n, _)
}
```

After the `if`, `n` has a new name `n₃`, with `n₃ === if n₁ > 100 { 100 } else { n₁ }`. `linear` splits on the `if`, so the hole is filled. A statement and an `if` expression that do the same thing now mean the same. A fact learned in one branch only, such as an index having returned there, is not in the context afterwards.

**A mutable borrow.**

```rust
struct Pair {
    a: u32,
    b: u32,
}

fn bump(p: &mut Pair, room: @(p.a < 100)) -> @(final!(p).a == p.a + 1 && final!(p).b == p.b) {
    let r = &mut p.a;
    *r += 1;
    _
}
```

- **A place has its own value names, and a whole value is its parts.** A field of a struct, a component of a tuple, and a field of an enum's variant are places, and the value of the whole at a point is its constructor applied to the values its parts have there. This is the unit that rustc's borrow checker works in.
- **A mutable borrow suspends the place it borrows, and no other.** While `r` lives, `p.a` has no value name, and `p.b` keeps its own: it can still be read, written, and borrowed.
- **The reference's target has names of its own.** The first equals the value the place had, and each write through the reference gives a new one. Here the target is `t₁ === p₁.a`, and after the write `t₂ === u32::wrap(t₁ + 1)`.
- **When the borrow ends, the value it ends with equals the target's name at that point,** and the place gets a new name equal to it. Without this the final value would be a symbol related to nothing. Here `p.a` becomes `t₂`, and `p` as a whole is `Pair { a: t₂, b: p₁.b }`, because `p.b` was never written.
- At return, the borrow that `p` holds ends at that value, so `final!(p)` is it. Both fields come from the constructed value by conversion, `room` puts `t₁ + 1` in range, and `linear` fills the hole.
- **A borrow of one element by indexing,** `&mut xs[i]`, suspends the whole sequence, which rustc lets nothing else borrow meanwhile, and at its end the sequence is its earlier value updated at that index. A pattern can lend several elements at once, as `let [a, b] = xs;` does for a `&mut [u32; 2]`. One equation for each of those loans would repeat the mistake below, so Locus keeps no fact about the elements when such loans end: the sequence gets a new name, known to have the length it had.
- **A borrow given to a call ends when the call returns,** unless something else in the callee's signature can hold it, as rustc decides from the signature (`contracts.final`): its result, or a place that another parameter lets the callee write, as in `fn stash<'a>(x: &'a mut u32, out: &mut Option<&'a mut u32>)`. Then it ends when whatever holds it is used for the last time. Either way the caller then knows of the place what the callee's proofs say of the value the borrow ended with.

**Several loans of one value.**

```rust
fn split(p: &mut Pair) -> (a: &mut u32, b: &mut u32, @(final!(p).a == final!(a) && final!(p).b == final!(b))) {
    (&mut p.a, &mut p.b, _)
}
```

Both reborrows outlive `split`. The value that `p`'s borrow ends with is known there as the constructor applied, for each part, to the value its reborrow ends with when one is outstanding, and to the part's current value when none is: `Pair { a: final!(a), b: final!(b) }`. An earlier wording of this RFC rebuilt the parent once for each loan, as its old value with that one part replaced. For `split` that gives two equations, and each wrongly holds the other field at its old value.

- A sibling written while another part is lent keeps what was written. After `let r = &mut p.a; p.b = 5; *r = 1;`, `p` is `Pair { a: 1, b: 5 }`.
- **A part that has been moved out has no value name** until it is initialized again, and while a part has none the whole has no value. Its other parts are still places of their own. Locus invents no snapshot for a value that is not all there.

**A loop is an induction.**

```rust
fn count_up() -> (n: u32, @(n <= 10)) {
    let mut n = 0;
    let mut bounded: @(n <= 10) = _;
    while n < 10 {
        n += 1;
        bounded = _;
    }
    (n, bounded)
}
```

- At the top, each place the loop writes gets a new name, about which the context holds nothing.
- A proof variable that the loop assigns is an *invariant* of the loop when its version proves its proposition at the names of the path into the loop, and at those of every path from the body back to the top, a `continue` included. Locus checks each of those.
- It then checks the body with a version that proves the proposition at the top's new names. That is the induction step, and it is the only thing assumed.
- A proof variable that the loop assigns and that is not an invariant has no version at the top. Reading it before it is assigned again is an error, as reading a variable that some path left uninitialized is in Rust.
- A proof variable that the loop does not assign keeps its version: a proof about the values it was made from.
- Leaving the loop because the condition did not hold carries what is known at the top, with the negated condition. A `break` carries what is known at the `break`.

**A `for` range is built once.** `for i in a..b` evaluates `a` and then `b` before the first iteration, and its fact is about those two values. `for i in 0..xs.len()` gives `i < xs.len()` for the current `xs` only while the loop does not write `xs`.

### Kept proof variables

`let mut ok: @(n < 10)` declares a template over the places it reads. Each assignment makes a new *version* of the variable's contents, whose type is the template at the value names of that moment: `@(n₁ < 10)`, and later `@(n₂ < 10)`.

- **No version is ever given another type.** After `n` is written, `ok` still holds a proof about the earlier value. This is what RFC 0004 meant by "a proof is about the values it was made from", and it is the one place where a variable's declared type is a template and not one proposition.
- **Only a local of type `@P` is such a variable.** A `let mut` of type `Option<@P>` keeps the proposition of its declaration, as every other type that holds a proof does.
- **It is not mutably borrowed, and no closure assigns it.** A `&mut` to it would need a type that follows the template, which no reference has.
- **At a join, Locus builds a new version by cases** on the condition, carrying each branch's proof along the join's equation. It proves the proposition at the joined names when every branch's version did at its own, and the `if` of the branches' propositions otherwise. The joined name is a variable, so this is a proof that elaboration constructs, not a type that it relabels.

### A borrow's final value

`contracts.final` kept a body from writing `final!`. That was a rule about spelling, and inference went around it:

```rust
struct Tally {
    hits: u32,
    count: Nat,
}

fn lend(t: &mut Tally) -> (r: &mut Tally, @(final!(r).count === final!(r).count)) {
    (t, _)
}

logic fn recover(n: Nat, same: @(n === n)) -> Nat {
    n
}

fn absurd(t: &mut Tally) {
    let (r, about_the_end) = lend(t);
    let predicted = logic! { recover(_, about_the_end) };
    r.count = logic! { predicted + 1 };
}
```

`recover(_, about_the_end)` infers its first argument from the proof's type, and so hands the body the count that `r` will end with, before the body writes it. The count would then be one more than itself.

**Until a mutable borrow ends, the value it ends with occurs only inside proofs and what they prove.** Every occurrence of it in a core term lies inside a term of a proof type, or inside the proposition of a proof type. A term of any other type that mentions it, and that is not part of a proof, is rejected. The check is on core terms, so it does not matter how the value got there: inferred for a `_`, or returned by a logic function.

- **A proof about a final value may be bound, combined with other proofs, and returned** before the borrow ends, and a lemma may be called at one, since its arguments are part of the proof it returns. `first_mut`, which returns a `&mut` into a pair with a proof that relates the pair's final value to the reference's, needs exactly that to prove its own result.
- **`Prop` is no exception.** A proposition is a logical value: it can be stored in a ghost field and read back. With `recover` at `Prop`, a body could store `prop!(!predicted)` through the borrow, and the proposition the borrow ends with would be its own negation, which proves `False`. RFC 0002 names this program as the liar. The first text of this RFC exempted `Prop` by its type, and a review found the hole. What a future proposition may be is what a proof proves, never a value of its own.
- **The restriction does not expose pending final values as independently usable data.** Proof witnesses remain inside proofs (`proofs.elimination`). RFC 0002 decision 126 allows an empty match on `@False` to return logical `!`: that has no constructor or witness to expose, and any resulting data expression still undergoes the core pending-final check. The exception supplies no runtime control flow, weakens no acquisition obligation, and must not be implemented by recovering a future value from a proof.
- Once the borrow has ended, the value is the one the place holds, and nothing restricts it.

### When two propositions are the same

Two types that hold logical values are the same when they are built the same way from the same types, and their propositions *convert* to the same core term. Conversion is five reductions, and nothing else:

1. arithmetic and comparisons on literals;
2. an `if` on a literal, a `match` on a constructor, and a field of a constructed value;
3. a call of a nonrecursive logic function, an explicitly called view included, becomes its body;
4. a call of a recursive logic function becomes its body only when the argument it recurs on is a constructor, or every argument any component of its own measure reads is a literal;
5. a constant, and a ghost `let` that is not `mut`, become their values.

Reductions 3 and 4 apply only where every name in the function's body could be written at the point of the call. `eq::unfold(f)` follows the same condition, and so does a term that a hole or a procedure finds: outside the module of a private name that its body reads, a function is known by the lemmas and contracts its module provides, and by no route by its body.

**I22, owner-adopted on 30 November 2026:** indirect recursion counts as recursion
for this classification. Each member of a recursive group follows reduction 4,
even if it has no direct self-call. RFC 0002's decision 131 checks decreases
between successive occurrences of the same function; conversion still has its
separate bounded unfolding policy. Neither mutual recursion nor a helper hides
an unfolding cycle. Literal calls may compute; symbolic calls stay folded, with
`eq::unfold` available under the existing visibility rule.

| Pair | Converts? | Why |
|---|---|---|
| `double(3)` and `6` | Yes | Reduction 4, on a literal |
| `double(n - 1)` and its body | No | `n` is not a literal; `eq::unfold(double)(n - 1)` proves the equation |
| `sorted(xs)` and its `forall` | Yes | Reduction 3 |
| A model and its body, outside the module of a private field it reads | No | The body names what cannot be written there, so the model is known by the type's contracts |
| `LIMIT > 0` and `true`, for `const LIMIT: u32 = 8` | Yes | Reductions 5 and 1 |
| `a + b` and `b + a` | No | A law of arithmetic is a proof, by `linear` |
| `0 < n` and `n > 0` | No | The same, so `logical-layer/proof-holder-other-proposition.reject.lc` stays rejected |
| `n₁ < 10` and `n₂ < 10` | No | A value name never unfolds |

- **This is what Rust does with types.** `[u8; 2 + 2]` and `[u8; 4]` are one type, and a type alias is transparent. Rust evaluates what it can and proves nothing, and so does conversion.
- **Reduction is lazy and bounded.** It is tried only as far as a comparison needs, within a fixed number of steps that the rule will state. A comparison that does not finish is an error, and not a finding that the two differ. The bound is about getting the same answer on every machine. That conversion proves nothing false rests on logic functions being total and on the kernel.
- **`compute()` takes its term from the goal.** For `a === b` it is `eq::refl(a)`, accepted when `a` and `b` convert. For a `Bool` used as a proposition it is `eq::refl(true)`. So `compute` is still a procedure, and what it finds is a term, which RFC 0003 had promised and could not give.

### Sequences

**Owner-adopted foundation (I06a).** `Seq`, `Maybe`, and comparable algebraic logical library types are ordinary strictly positive inductive definitions. A finite list-shaped sequence and an optional value can be defined using the same constructs available to a program; recursive operations obey ordinary totality checks. Their laws are proved from those definitions and checked in the kernel, not introduced as extra sequence axioms. This adopts the foundation, not an exact public constructor spelling, a kernel implementation, or a representation for maps. Inductive logical data have no runtime layout or allocation cost.

The existing operations below keep their meanings. In particular, an update out of range leaves the sequence unchanged. The proposed lemma library must prove bounds-sensitive read-after-update, length preservation, concatenation and splitting, and sequence extensionality (equal length plus pointwise `===` gives sequence `===`). These proofs remain work for the library; this decision does not make a proof hole or `linear` call those lemmas, does not add them to conversion, and does not assert that the spike's holes have been checked. The implementation/proof work is tracked in [standard-library](../../issues/standard-library.md). Generic `at` can discharge its impossible empty case using the adopted `unreachable(p: @False) -> !` interface of RFC 0002 decision 126.

- `s.len()`; `s.get(i)`, a `Maybe` that is empty outside the sequence; `s.at(i, p)`, for a proof `p` of `i < s.len()`; and `s.update(i, v)`, which a write to an element needs. The index is a `Nat`, and only a `Nat` ([RFC 0002](0002-logical-layer.md), decision 109). An earlier revision of this RFC indexed a sequence by an `Int`.
- **`s[i]` with no proof exists only where the element type has a default,** a term that Locus derives from the type's structure: `Int`, `Nat`, `Bool`, a sequence, a `Maybe`, a tuple or a logical struct without proof fields whose parts all have one, and the snapshot of a machine integer, a `bool`, or a struct, tuple, array, or slice built from those. A proof type, a type parameter, and an opaque snapshot have none.
- Outside the sequence, `s[i]` is that default, and the default never converts to anything, so nothing is known of it.
- An unrestricted `s[i]` would be unsound: the element at 0 of an empty `Seq<@False>` would be a proof of `False`. RFC 0002 had warned of this and left the operation as a placeholder.
- A `Nat` is made from an `Int` with a proof that it is not negative. So an `Int`, such as `i - 1`, is not an index until it is made one. How that is spelled is the library's.

### Finite collection sets and map keys

**Owner-adopted API and equality policy (I07b, 2026-11-26).** Logical collections
are `Set<K, E = Same>` and `Map<K, V, E = Same>`, with `E: Equiv<K>` from
[RFC 0006](0006-traits.md#adopted-equality-domains-and-policies).
`Map<K,V,E>::keys()` returns `Set<K,E>`: it preserves the key relation and
returns an unordered set, not a sequence. `Same` uses built-in `===`; when
`K: Equiv<K>`, `E=K` explicitly selects the type's own equivalence instead.
Logical `a == b` still selects `K`'s own `PartialEquiv<K>`, never an ambient
collection policy. The element/value types are logical; no representation is
selected by these public type parameters.

For a finite collection map its key set is finite. This does not decide a
future general infinite-set abstraction or its name. The membership condition
that the implementation must realize is:

```rust
iff(m.keys().contains(k), m.get(k) !== Maybe::None)
```

Membership and lookup must respect `E`: equivalent query keys have the same
membership and `===` lookup result. A key denotes its equivalence class; a map
cannot give conflicting values for two keys in that class. These are obligations
on the definitions and checked lemmas, not assumed set/map axioms or new proof
search rules. For the extensional-content sameness goal at one fixed policy,
map values are compared by built-in `===`, not by their optional `==` or by `E`.
A collection's own alternative `==` is separate. Two distinct nominal policy
types give distinct collection types even if they define the same relation;
conversion must be explicit. Changing policy can merge key classes, so a map
conversion also needs a specified conflict treatment, which remains open.

Extensional contents semantics must be proved from the chosen representation.
`===` is never overridden. A record holding a private `Seq<K>` still retains
its order in logical equality; privacy does not make permutations or different
representatives the same value. I07a's `eq::funext` proves equality of functions,
not automatically of an arbitrary record containing functions and other data.
Predicate, quotient and normalized-data representations have different proof
requirements and remain options, not choices made by this API.

**Adopted sorted-enumeration direction.** The owner settled set methods returning
`Seq` for appropriately ordered keys. The exact method/order-evidence interfaces
remain open, subject to these requirements:

- For `Set<K,Same>`, an order used for unique sorted enumeration must distinguish
  exact keys: `compare(a,b) === Equal` iff `a === b`, together with the total-order
  laws. Then the required result is the unique sorted, duplicate-free sequence
  containing exactly the finite set's keys. This states the target theorem;
  implementing it still needs suitable finite-support data or an approved
  construction, not extraction of a witness from a proof.
- A bare `K: OrdLogic` does not establish that condition. An order total modulo
  a chosen equivalence can tie values that differ under `===`. A sequence still
  exposes their order, so no uniqueness follows for exact keys without the
  stronger compatibility proof.
- For nontrivial `E`, ordering raw keys alone does not choose a canonical
  representative of each class. The even integers under the ordinary order
  have no least representative. Returning `Seq<K>` needs a suitable canonical
  representative/normalization policy (total, class-invariant, and selecting a
  member of each class) plus compatible ordering, or the API can instead return
  a sequence of classes with an appropriate class order. Neither mechanism is
  adopted. A hidden remembered representative is observable in a returned
  sequence and cannot coexist with extensional `===` by fiat.

[Finite map/set representation](../../issues/finite-map-set-representation.md)
retains the representation, positivity, finite-support, quotient/choice and
ordered-enumeration gates. The existing sequence API and proof elimination are
unchanged. The native tables' equivalence and Eq/Hash/Ord bridges must agree with
the selected `E`; this adds no runtime dispatch change or automatic bridge fact.
Runtime key retention now follows the I08a convention below; actual Eq/Hash/Ord/
`Borrow` compatibility and complete callable contracts remain separate work. The linked `.open` examples are future API/proof obligations, not
compiler-checked programs or promises that provisional method names exist.

### Runtime map key representatives

**Owner-adopted library convention (I08a, 2026-11-26).** The owner agreed to
record ordinary runtime map insertion as preserving an existing equivalent
concrete key and replacing only its value. If the key class was absent, the
incoming key is retained. Representative replacement is explicit, through
remove/reinsert or a separately specified replacement operation. The latter's
API and any atomicity guarantee are not chosen here.

The abstract `Map<K,V,E>` remains classes-to-values. A separate observer of a
runtime map's snapshot describes its retained keys/entries. Contracts for
`get_key_value`, removal returning the entry, and runtime key iteration must
refer to that observation; the query key or a canonical class representative
is not a substitute for the stored key. This describes normal returns and adds
no new unwind or borrow-restoration protocol. Iteration ordering remains a
separate contract, not the sorted logical-Set API.

The observer must be a function of information actually in the snapshot. Native
storage derives it from its supported memory observation. Wrapped storage's
checked or explicitly trusted contracts establish correspondence with the
native entries, but cannot recover a distinction discarded by `Unit` plus an
abstract class-to-value map. A wrapper can enrich its existing logical contents
and derive both observations from them; no redundant extra field, particular
representation, or custom snapshot override is mandated. Any native correspondence/retention fact taken on trust must be
listed under the existing `assumed.stated` and applicable library trust entries;
this convention introduces no implicit assumption. Key snapshot equality
observes only the snapshot footprint and does not establish arbitrary hidden
payload or physical identity.

[The convention chapter](../../conventions/map-keys-and-observers.md) gives the
concrete two-label example and normal-return cases: colliding insertion retains
the first key; lookup/removal exposes it; remove/reinsert changes it; equal
abstract maps can expose different retained keys. These are contract targets,
not new source signatures or compiler-checked programs. Actual Eq/Hash/Ord/Borrow
compatibility (I08b) is not adopted by this decision; the existing requirement
that the eventual bridge match `E` remains. Complete observer and method
contracts stay with [the library work](../../issues/standard-library.md).

### Where a snapshot is cut

RFC 0002 cuts a field that closes a cycle of references, so that every snapshot is finite, and said both that a type's snapshot is the same wherever it appears and that the cut field's references hold only addresses. Those two do not fit: with `struct Wrap<'a, T> { inner: &'a T }` and `struct Node<'a> { w: Wrap<'a, Node<'a>> }`, the `w` inside `Snap<Node>` is not a `Snap<Wrap<Node>>`.

- **A cut field has the type `CutSnap<F>`,** for its declared type `F`: the snapshot of `F` with every reference in it held as its address. It is defined for every `F`, has no implicit view, and is not `Snap<F>`, so it is not accepted where a `Snap<F>` is.
- **An explicit view or another logic function reads only snapshots,** so it reads nothing behind such an address. Otherwise a model would not be a function of the snapshot: two values with equal snapshots can have different referents there.
- **A function body may read the place behind a cut reference,** as it reads any place. The read gives the value name of that place's current version, and two reads with no write between give the same name.
- **A proof field reads nothing behind a cut.** With `struct A<'a> { next: &'a B<'a>, positive: @(next.value > 0) }`, where `B` holds a reference back to an `A`, the snapshot of an `A` holds `next` as an address, so `positive` would be a proof about something its own value does not hold. Such a proof field is rejected. An invariant over a cycle of references cannot speak of its neighbours for now.
- **Nor is such a proof field held inside a cut field.** `struct Checked<'a> { r: &'a u32, positive: @(*r > 0) }` is legal by itself. Inside a field that closes a cycle, every reference is an address, `r` included, and `positive` is left about nothing. So a type that holds such a proof field, at any depth and at the type arguments in use, has no `CutSnap`. `Checked` stays legal, with its ordinary snapshot, wherever it is not in a cut field; a type that would hold it in one is rejected, and so is `CutSnap<Checked>` written directly. This is a rejection and not an opaque snapshot: a proof field cannot be opaque about what it proves. The check is on the snapshot as cut, not on each declaration alone.

### What a proof may cite

| Kind of fact | Written as |
|---|---|
| A definition | Nothing: conversion |
| A fact in the context | `given(P)`, accepted only when `P` converts to a fact that is in the context at that point |
| A fact from a type | A lemma of Locus's library: `u8::range(x)`, for a place `x` of type `u8`, and `Nat::nonneg(n)` |

- **`given(P)` searches for nothing.** It is the written form of what a hole takes from the context, and is what lets a hole expand to a term (`proofs.procedures.expand`).
- **Expanding a hole may add a ghost `let`.** After `n += 1`, the fact in the context is about the value `n` had before, which the body can no longer spell. The expansion adds `let before = logic! { n };` where that value was current, and then writes `given(n === u32::wrap(before + 1))`. So a hole expands to a term and the names it needs, not always to a term alone.
- **A `_` for a value may be determined by the goal.** For a call whose result is a proof, the proposition required of the call determines values as the proofs passed to it do. This assumes nothing about the goal: the term that results must still have the type required, so `eq::refl(_)` is an error where `0 === 1` is required, and so is a call whose goal and whose arguments determine two different values. So `eq::refl(_)` can be written where `final!(r) === final!(r)` is required, and RFC 0002 decision 125 also permits the spelling when `r` names a live local loan. The body may still not bind the pending final value as independently stored data.
- **A case may still have no form in source.** Where a term would have to write out a value that a borrow has yet to end with, no live local binding names that loan, and neither its arguments nor its goal determine it, the hole cannot be written out. The promise of `proofs.procedures.expand` is narrowed by that much, and only in what can be printed back into source: every accepted proof still has a complete core term that the kernel checks.
- **A hole tries three things, in order:** a proof in scope or a fact in the context of the proposition required; `compute()`; and `linear` over all of them.
- **`linear` has a fixed theory:**
  - equality, with equal arguments giving equal results;
  - linear arithmetic on integers;
  - the connectives, and an `if` between two terms;
  - that the constructors of a data type are injective and distinct, and that two structs, tuples, or snapshots are equal exactly when their fields are. An opaque part of a snapshot counts as a field;
  - that a `Nat` is not negative, that a machine integer is in its range, and the two facts about `wrap`.
- **It never applies constructor reasoning to a proposition.** Any two proofs of one proposition are equal, so if `Exists::Witness` were injective, a proof with witness 0 and one with witness 1 would give `0 === 1`.
- It compares terms up to conversion, after a name that a fact says equals a literal is replaced by it. It instantiates no `forall`, multiplies no two variables, and knows nothing about sequences.

### Constants and statics

```rust
struct Certified {
    proof: @False,
}

static BAD: Certified = Certified { proof: logic! { BAD.proof } };
```

The logical data in the initializer of a constant or a static does not depend on the item itself: not directly, not through other constants and statics, not through logic functions, and not through a field of the item. While an initializer is checked, the item's own proof fields are not available. Statics whose addresses form a cycle at run time are still allowed.

## Rules

A new chapter, [Core terms](../../spec/core.md), and changes to five others.

| Rule | Examples |
|---|---|
| `core.elaboration` | `core/congruence-at-the-snapshot.accept.lc`, `core/congruence-through-a-model.reject.lc`, `core/rewrite-misses-a-field-read.reject.lc` |
| `core.values` | `core/value-known-by-a-fact.accept.lc`, `core/value-name-per-version.reject.lc` |
| `core.wrap` | `core/cast-in-range.accept.lc`, `core/wrap-written-out.accept.lc`, `models/captured-fields-wrap-written.accept.lc`, `core/cast-wraps.reject.lc`, `core/difference-may-wrap.reject.lc` |
| `core.conversion` | `core/constant-unfolds.accept.lc`, `core/conversion-by-evaluation.accept.lc`, `core/predicate-used-as-its-body.accept.lc`, `core/unproved-index-of-integers.accept.lc`, `core/conversion-is-not-arithmetic.reject.lc`, `core/private-body-stays-folded.reject.lc`, `core/recursive-call-stays-folded.reject.lc`, `proofs/unfold-private-body.reject.lc`, `core/mutual-call-stays-folded.reject.lc`, `logical-layer/mutual-local-measures.accept.lc`, `logical-layer/lexicographic-decrease.accept.lc` |
| `core.sequences.inductive` | `core/inductive-library-data.accept.lc`, `core/inductive-sequence-negative-position.reject.lc`, `core/index-with-a-proof.accept.lc` |
| `core.sequences` | `core/index-with-a-proof.accept.lc`, `logical-layer/int-to-nat-with-proof.accept.lc`, `logical-layer/nat-index.accept.lc`, `core/index-without-bounds.reject.lc`, `logical-layer/int-index.reject.lc`, `logical-layer/nat-index-written-as-int.reject.lc` |
| `core.sequences.default` | `core/predicate-used-as-its-body.accept.lc`, `core/unproved-index-of-integers.accept.lc`, `core/unproved-index-of-units.accept.lc`, `models/model-defined-for-every-snapshot.accept.lc`, `core/index-outside-is-unknown.reject.lc`, `core/unproved-index-of-proofs.reject.lc` |
| `models.snapshots` | `logical-layer/equal-models-equal-field-models.accept.lc`, `models/captured-fields-wrap-written.accept.lc`, `models/derive-model-for-recursive-type.accept.lc`, `models/derive-model-with-cell-field.accept.lc`, `models/derived-model-equal-fields.accept.lc`, `models/derived-model-keeps-proof-holder.accept.lc`, `models/field-of-capture-and-capture-of-field.accept.lc`, `models/generic-snapshot-at-cycle.accept.lc`, `models/integer-snapshots-are-one-type.accept.lc`, `models/read-through-cut-reference.accept.lc`, `models/snapshot-of-vector-without-model.accept.lc`, `models/snapshot-through-generic-view.accept.lc`, `models/snapshot-through-reference.accept.lc`, `models/snapshot-unchanged.accept.lc`, `models/snapshots-equal-fields.accept.lc`, `traits/binding-to-a-snapshot-type.accept.lc`, `collections/vector-snapshot-is-not-a-sequence.reject.lc`, `logical-layer/equal-models-not-equal-fields.reject.lc`, `models/captured-fields-do-not-wrap.reject.lc`, `models/equal-snapshots-say-nothing-of-addresses.reject.lc`, `models/model-through-a-cut.reject.lc`, `models/snapshot-through-generic-cycle.reject.lc`, `models/snapshot-through-reference-cycle.reject.lc` |
| `models.snapshots.cut` | `models/body-reads-behind-a-cut.accept.lc`, `contracts/invariant-reads-behind-a-cut.reject.lc`, `models/model-through-a-cut.reject.lc`, `models/proof-field-inside-a-cut-field.reject.lc` |
| `models.snapshots.opaque` | `models/foreign-field-marked-opaque.accept.lc`, `models/foreign-field-unmarked.accept.lc`, `models/marked-struct-captured.accept.lc`, `models/opaque-field-read-as-a-place.accept.lc`, `models/opaque-field-through-the-snapshot.accept.lc`, `models/opaque-fields-of-two-types.accept.lc`, `snapshots/opaque-unit.accept.lc`, `models/snapshot-of-union.reject.lc`, `models/unmarked-struct-captured.reject.lc`, `models/unmarked-struct-model-declared.reject.lc`, `snapshots/field-erasure-attribute.reject.lc`, `snapshots/opaque-payload.reject.lc` |
| `logic.ghost.type-identity` | `core/conversion-by-evaluation.accept.lc`, `logical-layer/proof-holder-same-proposition.accept.lc`, `traits/binding-to-a-snapshot-type.accept.lc`, `traits/binding-to-the-same-proof.accept.lc`, `core/conversion-is-not-arithmetic.reject.lc`, `core/value-name-per-version.reject.lc`, `logical-layer/proof-holder-other-proposition.reject.lc`, `runtime/proof-holder-keeps-its-proposition.reject.lc`, `traits/binding-in-a-where-clause.reject.lc`, `traits/binding-to-a-false-proof.reject.lc` |
| `logic.const.well-founded` | `logical-layer/logical-constant-chain.accept.lc`, `logical-layer/proof-from-logic-in-associated-constant.accept.lc`, `logical-layer/constant-built-by-a-call.reject.lc`, `logical-layer/logical-constant-cycle.reject.lc`, `logical-layer/runtime-call-in-associated-constant-proof.reject.lc`, `logical-layer/runtime-call-in-const-generic-associated-constant.reject.lc`, `logical-layer/runtime-call-in-constant-proof.reject.lc`, `logical-layer/runtime-call-in-static-proof.reject.lc`, `logical-layer/static-justifies-itself.reject.lc`, `logical-layer/statics-justify-each-other.reject.lc` |
| `collections.vec.element-loan` | `collections/element-lent-mutably.accept.lc`, `collections/push-into-row.accept.lc`, `collections/element-lent-without-bounds.reject.lc`, `collections/element-loan-replaced.reject.lc` |
| `contracts.final` | `collections/element-lent-mutably.accept.lc`, `contracts/final-value-at-return.accept.lc`, `contracts/final-value-in-a-proof.accept.lc`, `contracts/local-borrow-final.accept.lc`, `contracts/returned-borrow.accept.lc`, `runtime/reference-reassigned-as-a-whole.accept.lc`, `runtime/two-reborrows-returned.accept.lc`, `runtime/write-through-a-held-reference-seen.accept.lc`, `runtime/write-through-a-reborrow.accept.lc`, `collections/element-loan-replaced.reject.lc`, `contracts/final-escapes-through-parameter.reject.lc`, `contracts/final-in-ghost-write.reject.lc`, `contracts/final-reads-no-place.reject.lc`, `contracts/final-through-captured-lifetime.reject.lc`, `contracts/wrong-final.reject.lc`, `runtime/borrow-kept-by-another-parameter.reject.lc`, `runtime/reference-replaced-by-a-call.reject.lc`, `runtime/write-through-a-held-reference.reject.lc`, `runtime/write-through-a-reference-to-a-reference.reject.lc` |
| `contracts.final.pending` | `contracts/final-value-by-the-goal.accept.lc`, `contracts/final-value-in-a-proof.accept.lc`, `contracts/lemma-at-a-final-value.accept.lc`, `contracts/final-proposition-recovered-by-inference.reject.lc`, `contracts/final-value-recovered-by-inference.reject.lc` |
| `contracts.invariants.reads` | `contracts/invariant-reads-through-shared-reference.accept.lc`, `contracts/invariant-reads-behind-a-cut.reject.lc`, `contracts/invariant-reads-through-mut-reference.reject.lc`, `models/proof-field-inside-a-cut-field.reject.lc` |
| `proofs.holes` | `proofs/hole-from-branch-and-arithmetic.accept.lc`, `proofs/forall-not-used-by-hole.reject.lc`, `proofs/hole-needs-a-lemma.reject.lc` |
| `proofs.procedures.compute` | `core/constant-unfolds.accept.lc`, `proofs/compute-closed-term.accept.lc`, `proofs/compute-open-term.reject.lc` |
| `proofs.procedures.linear` | `proofs/data-constructors-are-distinct.accept.lc`, `proofs/equality-chain-by-procedure.accept.lc`, `proofs/hole-from-branch-and-arithmetic.accept.lc`, `proofs/linear-with-division.accept.lc`, `proofs/procedure-given-its-facts.accept.lc`, `proofs/hole-needs-a-lemma.reject.lc`, `proofs/linear-product-of-variables.reject.lc`, `proofs/proof-constructors-are-not-distinct.reject.lc` |
| `proofs.procedures.expand` | `contracts/final-value-by-the-goal.accept.lc`, `proofs/equality-chain-as-term.accept.lc`, `proofs/equality-chain-by-procedure.accept.lc`, `proofs/hole-written-out-with-an-earlier-value.accept.lc` |
| `proofs.equality` | `core/congruence-at-the-snapshot.accept.lc`, `proofs/equality-chain-as-term.accept.lc`, `proofs/rewrite-with-equality.accept.lc`, `core/congruence-through-a-model.reject.lc`, `core/rewrite-misses-a-field-read.reject.lc`, `proofs/equality-chain-mismatched.reject.lc`, `proofs/reflexivity-of-two-values.reject.lc` |
| `proofs.unfold` | `proofs/unfold-logic-function.accept.lc`, `proofs/unfold-declared-proposition.reject.lc`, `proofs/unfold-private-body.reject.lc` |
| `proofs.values.inferred` | `contracts/final-value-by-the-goal.accept.lc`, `contracts/lemma-at-a-final-value.accept.lc`, `proofs/inferred-value-from-the-goal.accept.lc`, `proofs/inferred-values.accept.lc`, `contracts/final-value-recovered-by-inference.reject.lc`, `proofs/inferred-value-determined-twice.reject.lc`, `proofs/inferred-value-from-a-procedure.reject.lc`, `proofs/inferred-value-undetermined.reject.lc`, `proofs/reflexivity-of-two-values.reject.lc` |
| `proofs.facts.named` | `proofs/named-condition.accept.lc`, `runtime/named-sum-as-checked.accept.lc`, `proofs/named-condition-after-branch.reject.lc`, `runtime/named-sum-may-wrap.reject.lc` |
| `proofs.facts.types` | `proofs/range-of-a-machine-integer.accept.lc`, `proofs/range-of-a-nat.reject.lc` |
| `proofs.given` | `proofs/given-a-branch-condition.accept.lc`, `proofs/given-what-an-index-returned.accept.lc`, `proofs/hole-written-out-with-an-earlier-value.accept.lc`, `proofs/given-a-fact-that-is-not-there.reject.lc` |
| `runtime.facts` | `core/value-known-by-a-fact.accept.lc`, `proofs/given-a-fact-that-is-not-there.reject.lc`, `runtime/fact-from-one-branch.reject.lc` |
| `runtime.conditions` | `proofs/given-a-branch-condition.accept.lc`, `runtime/condition-writes-in-right-operand-joined.accept.lc`, `runtime/debug-check-known-inside-its-branch.accept.lc`, `runtime/loop-condition-writes-exit-known.accept.lc`, `runtime/named-call-result.accept.lc`, `runtime/named-sum-as-checked.accept.lc`, `runtime/condition-writes-in-right-operand.reject.lc`, `runtime/named-sum-may-wrap.reject.lc` |
| `runtime.arith.wrapping` | `contracts/cursor-replaced-whole.accept.lc`, `core/cast-in-range.accept.lc`, `core/wrap-written-out.accept.lc`, `models/captured-fields-wrap-written.accept.lc`, `runtime/midpoint-in-range.accept.lc`, `runtime/sum-in-range.accept.lc`, `core/cast-wraps.reject.lc`, `core/difference-may-wrap.reject.lc`, `models/captured-fields-do-not-wrap.reject.lc`, `runtime/sum-may-overflow.reject.lc` |
| `runtime.writes` | `runtime/element-write-keeps-length.accept.lc`, `runtime/field-write-updates-the-value.accept.lc`, `runtime/sibling-written-during-a-borrow.accept.lc`, `runtime/write-through-a-box-field-keeps-sibling.accept.lc`, `runtime/write-through-a-box-seen.accept.lc`, `runtime/write-through-a-held-reference-seen.accept.lc`, `runtime/write-through-a-box-field.reject.lc`, `runtime/write-through-a-box.reject.lc`, `runtime/write-through-a-held-reference.reject.lc`, `runtime/write-through-a-reborrow-of-a-box.reject.lc`, `runtime/write-through-a-reference-to-a-reference.reject.lc` |
| `runtime.borrows` | `runtime/borrow-kept-by-another-parameter-and-used.accept.lc`, `runtime/elements-lent-by-a-pattern-and-written.accept.lc`, `runtime/reference-reassigned-as-a-whole.accept.lc`, `runtime/reference-replaced-by-a-call-and-used.accept.lc`, `runtime/sibling-written-during-a-borrow.accept.lc`, `runtime/two-reborrows-returned.accept.lc`, `runtime/write-through-a-held-reference-seen.accept.lc`, `runtime/write-through-a-reborrow.accept.lc`, `runtime/write-through-a-reference-in-one-branch.accept.lc`, `snapshots/storage-through-borrow.accept.lc`, `collections/element-loan-replaced.reject.lc`, `runtime/borrow-kept-by-another-parameter.reject.lc`, `runtime/elements-lent-by-a-pattern.reject.lc`, `runtime/reborrow-ends-with-its-last-write.reject.lc`, `runtime/reference-field-reassigned.reject.lc`, `runtime/reference-in-a-struct-replaced-through-a-reference.reject.lc`, `runtime/reference-replaced-by-a-call.reject.lc`, `runtime/reference-replaced-through-a-reference.reject.lc`, `runtime/reference-retargeted-in-a-loop.reject.lc`, `runtime/references-joined.reject.lc`, `runtime/references-swapped.reject.lc`, `runtime/sibling-frozen-by-a-borrow.reject.lc`, `runtime/write-through-a-reborrow-of-a-box.reject.lc` |
| `runtime.proofs.assigned` | `runtime/kept-proof-assigned-again.accept.lc`, `runtime/kept-proof-on-every-path.accept.lc`, `runtime/loop-invariant-by-induction.accept.lc`, `runtime/kept-proof-borrowed.reject.lc`, `runtime/kept-proof-left-behind.reject.lc`, `runtime/loop-condition-writes.reject.lc`, `runtime/proof-holder-keeps-its-proposition.reject.lc` |
| `runtime.joins` | `runtime/assert-gives-its-condition.accept.lc`, `runtime/clamp-after-a-branch.accept.lc`, `runtime/condition-writes-in-right-operand-joined.accept.lc`, `runtime/kept-proof-on-every-path.accept.lc`, `runtime/loop-keeps-a-fact.accept.lc`, `runtime/write-through-a-reference-in-one-branch.accept.lc`, `runtime/fact-from-one-branch.reject.lc`, `runtime/kept-proof-on-one-path.reject.lc`, `runtime/references-joined.reject.lc` |
| `runtime.loops` | `runtime/binary-search-found.accept.lc`, `runtime/element-write-keeps-length.accept.lc`, `runtime/loop-condition-writes-exit-known.accept.lc`, `runtime/loop-invariant-by-induction.accept.lc`, `runtime/loop-keeps-a-fact.accept.lc`, `runtime/loop-condition-writes.reject.lc`, `runtime/loop-invariant-missed-at-continue.reject.lc`, `runtime/loop-loses-a-fact.reject.lc`, `runtime/reference-retargeted-in-a-loop.reject.lc`, `runtime/while-let-scrutinee-writes.reject.lc` |
| `runtime.loops.for-range` | `runtime/for-over-a-range.accept.lc`, `runtime/for-over-an-iterator.reject.lc`, `runtime/range-bound-written-while-built.reject.lc`, `runtime/range-bounds-built-once.reject.lc` |

## Interactions

| Area | Effect |
|---|---|
| Types | Two types that hold logical values are the same up to conversion of their propositions. `CutSnap<F>` is a new snapshot type. A kept proof variable's declared type is a template |
| Propositions and proofs | Every rule about equality, rewriting, inferred values, and conversion is stated on core terms. `given` and the type lemmas are new term forms. `linear`'s theory is a closed list |
| Ownership and mutation | A mutable borrow suspends the borrowed place's name, and its end is tied to the target's last write. A write to a part gives the whole a new name. Joins and loop tops say what each place is afterwards |
| Erasure and runtime behavior | None. Nothing here runs: `u32::wrap` is a logic function, and `given` is a proof |
| Rust interoperability | None. No Rust program is rejected that was accepted, and plain Rust still owes no proof |
| Diagnostics | A value name is shown as its place and where it got that value. An error from `linear` can say which fact about `wrap` was missing. Overrunning the step bound has its own error |
| Trust model | None added. The context's rules are part of `trusted.obligations`, whose entry now says so, with tests of each rule against rustc in a debug and a release build |

## Alternatives

**Conversion only where a proof writes it.** Type identity stays "the same core term", and a proof says `conv` each time it crosses a definition. Then a proof of `sorted(xs)` cannot be called as its `forall` without a step, and every model crossing is written. The owner chose conversion in type identity.

**`compute()` as a primitive form of proof.** The first draft of this proposal had it. A second review pointed out that conversion, how a proof says "by conversion", and search are three things. With conversion in type identity, `eq::refl` is the form, and `compute` stays a procedure.

**A condition with a call cannot be named.** Stricter than needed: the proof says only that this one result was `true`.

**A pending proof that can only be bound, moved, and returned.** This was the wording the owner and the second review saw. A function such as `first_mut` could not then prove its own result, which relates two final values, and `contracts/returned-borrow.accept.lc` would be rejected. What must not happen is a *value* computed from a final value, and the rule now says that.

**Every stale proof read is an error.** A proof about earlier values is still a proof, and RFC 0004 keeps it usable. Only a proof variable that a loop assigns and does not keep on every path has no version, because there is no one proposition it would prove.

**A total `s[i]` at every type, with an unspecified value outside.** Unsound for an element type with no values.

**Making the whole cut field opaque.** Simpler, and it loses the field's parts that are not references.

**Keeping a final value out of every type but proofs and `Prop`.** This was the first text of this RFC. A `Prop` can be stored, so the liar was still accepted.

**Rebuilding a parent once for each loan.** Also the first text. It is right for one loan and wrong for two, for the fields of a struct and for the elements of an array alike.

**Rejecting a borrow of a value that is partly moved out,** or calling such a value "known by its type". The first would reject valid Rust. The second invents a whole value where there is none.

**Letting `eq::unfold` show a body that conversion will not.** Then a module's private representation is part of what its users' proofs rest on, and the claim that such a function is known by its contracts is false.

**Cutting only the references that close the cycle.** Then `Checked` above could sit inside a cut field with its referent intact. It needs the snapshot of a cut field to say which references are cut, which RFC 0002's rule does not. Rejecting the composition is the smaller change, and this one can follow.

**Letting a body write `final!` inside a proof.** Decided in RFC 0002, decision 125: the spelling is allowed for a live local mutable-reference loan, only inside proofs and their propositions. The core-term restriction in this RFC is unchanged. `contracts/final-reads-no-place.reject.lc` still rejects because its loan has already ended; its old signature-only diagnostic changes. Internal typing tokens do not supply future data or weaken the kernel obligation.

**Widening conversion with laws of arithmetic or with facts about value names.** Then whether two types are the same would depend on a proof search, and RFC 0002's rule that a proof about one version never fits another by computation alone would go.

## Prior art

- **Lean 4** identifies types up to definitional equality, with proof irrelevance, and keeps `Eq` apart from `BEq`. Locus's conversion is a small part of Lean's: it never unfolds a recursive function on a variable, which is where Lean's unfolding needs heuristics.
- **Rust** evaluates constant expressions in types and treats aliases as transparent, and proves no equations between generic constant expressions.
- **RustHornBelt and Creusot** make a mutable borrow's final value a prophecy, and keep it out of ghost code and snapshots for the reason given above.
- **Dafny and Verus** treat indexing a sequence outside its length as an unspecified value. Both can, because every type in their logics has a value. Locus's proof types do not.
- **Compilers in SSA form** give each assignment a new name and join names at control-flow merges, which is what value names and joins are.

## Unresolved questions

**Decided by the owner on 2026-11-21,** in two rounds, after the reviews of PR #25.

1. **Logical code is elaborated to core terms, and conversion is part of when two types are the same.** Shown the core, five reductions, `u32::wrap`, and a choice between conversion in type identity and conversion only where written: "I'm okay with your recommendation and the rest of the idea looks reasonable." The recommendation was conversion in type identity, the five reductions, a constant and a ghost `let` as transparent while a runtime value stays a variable, and `<` and `>` kept separate.
2. **Joins, kept proof variables, cut snapshots, indexing, `given`, and `linear`'s theory,** as this RFC has them, and four rules put for confirmation: a borrow's final value, `for` ranges, initializers, and writes. "I'm okay with this", with a request for a summary to put to a second reviewer before anything was written.
3. **Written as a new RFC,** after that review and a revised summary: "Go for it please."
4. **Five corrections after a review of this text,** which found that `Prop` had been exempted from the rule on final values, that a parent was rebuilt wrongly when two parts were lent, that a proof field could read past a cut, that an expanded hole could not name an earlier value, and that `eq::unfold` showed a private body. Shown a fix for each with a recommendation: "go with your recommendations". A review of those corrections found four cases that they did not cover, and one wrong wording. Those are corrected too, and are listed below as still for the owner.

**Decided by the owner on 2026-11-25,** on an adversarial review of the specification at `c2818cd`. Its ten findings, F1 to F10, were put to the owner with a recommendation for each, and the owner said: "I'm good with all your recommendations, yes. Also when you make changes, please include all your examples in litmus if possible so that these class of issues don't break again." The owner approved recommendations of the review, not these rule texts: what the writing chose is item 9 below. Each program of the review that shows a finding is now a decided example, with the outcome the fixed rule gives, beside adversarial variants of the same class. The findings on other RFCs' rules are recorded there: [RFC 0002](0002-logical-layer.md#unresolved-questions)'s decisions 120 to 124, [RFC 0006](0006-traits.md#decided-by-the-owner)'s 15 and 16, and [RFC 0008](0008-snapshot-capture-and-views.md#unresolved-questions)'s.

5. **A mutable reference keeps a known target only while it is not replaced** (finding F1). `runtime.borrows` spoke of the target of a reference as one place for the whole life of the borrow, so a reference replaced through a `&mut &mut`, or by a call given it mutably, still ended "its" borrow with the new target's value. The review's two programs proved `a == 7` of an `a` that is 1: rustc compiles both, and they print `a = 1`, `b = 7`. Now an assignment to a whole local that holds references, where rustc's borrow facts end the old loans, ends those borrows with their targets' values there; and every other way in which a place that holds a mutable reference may come to hold another, through a reference or a `Box`, by a call given it mutably, by an assignment after which rustc keeps the loan, or at a join or the top of a loop, leaves nothing known of the value that the borrows it carried end with, in a `final!` too. `contracts.final` and `collections.vec.element-loan` say what that leaves of `final!` and of the vector's final relation, and `runtime.joins` points to it, which also answers the review's finding F10.5, a join of two references. Eleven examples, in `runtime/` and `collections/`.
6. **A write through a `Box` or a held `&mut` gives the holder a new value name** (finding F3). A snapshot follows those pointers, so the referent is a part of the holder's value: `runtime.writes` and `runtime.borrows` now say so, for a write and for the end of a borrow of the referent. Eight examples, the review's two among them.
7. **A `while` leaves with what is known after its condition's writes** (finding F7), which this RFC had left for later. `runtime.loops` says it, and that a `while let` leaves with what is known after its scrutinee was evaluated. `runtime.conditions` says that a write in a condition takes effect where it is evaluated, and that one in the right operand of `&&` or `||` is as a write in one branch of an `if`. Five examples.
8. **`Unit` has a default** (with finding F2): `core.sequences.default` lists it, and names an abstract external snapshot, not an opaque one, among the types with none, since [RFC 0008](0008-snapshot-capture-and-views.md) made the snapshot of `Opaque<T>` `Unit`.

**Partially decided by the owner in I07b on 2026-11-26:** add logical `Set<K>` and make `Map<K,V>::keys()` return it. [The API record above](#finite-collection-sets-and-map-keys) states the membership obligation and explicitly leaves the representation, proofs, enumeration, and runtime key policy open. It adds no set axioms or new spec rule before those details are specified.

**Still for the owner.** Each is written into the rules and examples as proposed.

1. **A final value occurs only inside proofs and what they prove.** The summary said that a proof about one could only be bound, moved, and returned, which would have kept `first_mut` from proving its own result. The first text of this RFC then exempted `Prop`, which was unsound. The rule as it stands is the owner's fourth decision above, and its exact statement is this RFC's.
2. **What the second review changed,** which the owner saw in the revised summary: constructor reasoning for data types only; a kept proof at a join built by cases; the induction rule for loops, and that a proof variable which is not an invariant has no version at the top; a borrow's end tied to the last write; `CutSnap` cutting every reference; a derived default for unproved indexing; and `compute` taking its term from the goal.
3. **The list of types that have a default.**
4. **The names** `given`, `u8::range`, `Nat::nonneg`, and `CutSnap`.
5. **That overrunning the step bound is an error,** and the bound's value, which is not chosen.
6. **That a `let mut` of type `Option<@P>` is not a kept proof variable.**
7. **That a part moved out has no value name, and its whole no value.** The recommendation put to the owner said that partial moves would be rejected, which would have refused valid Rust.
8. **What the review of the corrections added:** a borrow given to a call may be held by anything in the callee's signature, not by its result alone; loans of several elements made by a pattern leave no fact about the elements; a proof field that reads through a reference cannot be held in a cut field; a `_` for a value may be determined by the goal; and one kind of proof has no form in source.
9. **What the writing of decisions 5 to 8 chose,** which the owner did not see:
    - **The line for a replaced reference is where rustc ends the loan.** An assignment to a whole local keeps known the borrows it ends, as `r = &mut b` does. An assignment to a field that holds a reference does not, because rustc keeps the loan alive there: rustc 1.97 rejects a read of `a` after `h.m = &mut b` while `h` is still used, though nothing could write `a` through `h.m` any more. `runtime/reference-field-reassigned.reject.lc` pins it, and a whole assignment made while a reborrow of the old reference is in use falls on the same side, since rustc keeps the loan there too. Taking every assignment that follows no reference as known would accept more, by the same argument that makes the whole local sound.
    - **A join of references, and the top of a loop that writes one, leave nothing known of each place whose loan they may carry.** After `let r = if c { &mut a } else { &mut b }; *r = 7;` not even `c ==> a == 7` is known (`runtime/references-joined.reject.lc`). Keeping an `if` of the two targets would accept more.
    - **A call given a place that holds a mutable reference forgets the borrowed places even where its contract speaks of the holder.** `final!(h).m == 2` is about the value that `h.m` refers to, which `runtime/write-through-a-held-reference-seen.accept.lc` uses, and says nothing of which place that is.
    - **The places that lose their facts are those whose loans flow into a lifetime of the written place's type, by rustc's borrow facts,** as the review proposed, and nothing new is trusted for it: `trusted.rustc.borrowck` already covers which loans flow into which lifetimes, and where each borrow ends.
    - **A shared reference is not part of decisions 5 and 6.** Nothing writes through one but interior mutability, whose snapshot is `Unit`.
    - **A `while let` gives no fact, when it is left, that its scrutinee did not match.** `runtime.patterns` gives facts only where a pattern matched, and this change adds none.
    - **`&&` and `||` are a join for the places their right operand writes,** as an `if` is, and the context after them is the join's.
    - **The `Unit` default, and "abstract external snapshot"** for what has none, in `core.sequences.default`.

**Left to later work:**

- Which operations are understood, and on which types, is decided since: [RFC 0004](0004-runtime-code.md#understood-operations) has two closed lists.
- What a verified function's summary of the places it may write records ([runtime-semantics](../../issues/runtime-semantics.md)).
- Implementing I22's same-function decrease obligations, path summaries and
  tuple proof construction; the adopted user interface is local `decreases`
  annotations and ordinary proofs, as RFC 0002 decision 131 records.
- Shifts and bitwise operations on integers, which RFC 0004 leaves out for now.
- The lemmas that tie a model to a snapshot's length. [RFC 0002](0002-logical-layer.md) has since decided that the contracts of Locus's library are stated on the elements' snapshots (its decision 117), and has the lemma for a `Vec` of Locus's library, `Vec::<T>::model_len`. The same lemma for an array or a slice, and the lemmas on sequences, are the library's ([standard-library](../../issues/standard-library.md)).
- A small checked slice of this core, which the second review recommends: arithmetic, a join, one loop, and one mutable reborrow.
- What the review of this text left for later: a proof carried through several exits of a loop; equations between sequences; and what is known of a place that is partly moved out or not yet initialized when a borrow of it ends. A loop's condition that writes a place, the first of them, is decided since (decision 7).
- The remaining findings of the reviews, which this RFC does not touch.
