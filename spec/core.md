# Core terms

Logical code is not checked as it is spelled. It is translated to a small language of typed terms, and the rules about proofs are stated on those. [RFC 0005](../design/rfcs/0005-core-terms.md) explains the design.

## Elaboration

r[core.elaboration]
Logical code is elaborated to *core terms* before any rule of this specification about equality, rewriting, inferred values, or conversion applies, and those rules speak of core terms, not of how a program spells them. In a core term, a place is the value name of the version it has at that point, with its projections; a runtime place that logical code reads is its capture, the snapshot of that ([`models.observation`](models.md)), as an argument too; and `snap(x)` is the value name itself.

r[core.values]
A value name stands for the snapshot of one version of a runtime place ([`proofs.versions`](proofs.md)). It is a variable: conversion never replaces it by another term, and what is known of it is the facts in the context ([`runtime.facts`](runtime.md)). Two versions of one place have two value names, whatever values they hold.

r[core.wrap]
For a machine integer type `T` of `w` bits, with `M` the `w`th power of two, `wrap` at `T` of an integer `x` is the Euclidean remainder of `x` by `M` when `T` is unsigned, and the Euclidean remainder of `x + M/2` by `M`, less `M/2`, when `T` is signed. The Euclidean remainder is never negative. A program writes it as a logic function of the type, as in `u32::wrap(a + b)`.

## Conversion

r[core.conversion]
Two core terms *convert* when these reductions bring them to the same term, up to the names of bound variables: arithmetic and comparisons on literals; an `if` on a literal, a `match` on a constructor, and a field of a constructed value; a call of a nonrecursive logic function, an explicitly called view included, which becomes its body; a call of a recursive logic function, which becomes its body only when the argument it recurs on is a constructor or, for a declared measure, every argument any component of its own measure reads is a literal; either only where every name in the body could be written at the point of the call; and a constant or a ghost `let` that is not `mut`, which becomes its value. A function that can call itself indirectly, through other functions or callbacks, is recursive for this rule: every member of a recursive group follows the recursive reduction restriction, even without a direct self-call. Nothing else converts: no law of arithmetic, and no fact about a value name. A proof of pointwise equality does not make two logical functions convert: function extensionality requires the explicit theorem of [`proofs.equality.funext`](proofs.md#constructing-proofs), and its result is a proof rather than a conversion rule. Reduction is tried only as far as a comparison needs, within a fixed number of steps, and a comparison that does not finish within it is an error, not a finding that the terms differ.

## Sequences

r[core.sequences.inductive]
`Seq<A>`, `Maybe<A>`, and similar algebraic logical library types are ordinary strictly positive inductive definitions. Their constructors, eliminators, and recursively defined operations are checked by the same logical core as a program's own logical types; the library supplies checked proofs of their laws rather than additional sequence-specific axioms. Sequence values are finite. The operations below retain their stated behavior, including bounds and out-of-range cases. This rule does not select constructor visibility, a kernel backend, or a representation for `Map`, and does not make `linear` or a proof hole apply sequence lemmas implicitly.

r[core.sequences]
A sequence has a length, `s.len()`, which is a `Nat`, and is indexed by a `Nat`, and only by a `Nat`: `s[i]`, `s.get(i)`, `s.at(i, p)`, and `s.update(i, v)` each take one. An `Int`, such as the result of a subtraction, is not an index until it is turned into a `Nat`, which needs a proof that it is not negative ([`logic.arith.int-to-nat`](logical-layer.md#logical-types)). `s.get(i)` is a `Maybe` of the element at `i`, which is empty when `i` is not less than the length. `s.at(i, p)` is the element at `i`, for a proof `p` of `i < s.len()`. `s.update(i, v)` is the sequence with `v` at `i`, of the same length, and is `s` itself when `i` is outside it.

r[core.sequences.default]
`s[i]`, with no proof, is allowed only when the element type has a *default*, a term that Locus derives from the type's structure: `Int`, `Nat`, `Bool`, `Unit`, a sequence, a `Maybe`, a tuple or a logical struct without proof fields whose parts all have one, and the snapshot of a machine integer, of a `bool`, or of a struct, tuple, array, or slice built from those, `Unit` among them, which is the snapshot of `()`, of `Opaque<T>`, and of an `UnsafeCell<T>` or a type built on one ([`models.frozen-data`](models.md)). A proof type, a type parameter, and an abstract external snapshot ([`models.snapshots.opaque`](models.md)) have none. `s[i]` is the element at `i` when `i` is inside the sequence, and otherwise the default, which converts to nothing else: nothing is known of it.
