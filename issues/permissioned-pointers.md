# Permissioned pointers, and a standard library with no `unsafe` code of its own

- **Kind:** design
- **Status:** open
- **Blocks:** The standard library's RFC ([standard-library](standard-library.md)), which is to build Locus's collections on them
- **Rules:** `logic.unverified.plain-rust`, `logic.unsafe.invariant`

## Scope

RFC 0002's decision 59 records the owner's direction: Locus's own library provides permissioned pointers and builds `Box`, `Vec`, and the other collections on them in verified Locus, with no `unsafe` code of their own, and Rust's standard library stays available without proofs.

A permissioned pointer is an address together with a ghost permission: a value that only one holder can have, that says which memory the holder may use and what it holds, and that is erased like any ghost value. Verus's `PPtr` and `PointsTo` are the model.

This issue is the design of the pointers and of what they need from the language. A [spike](../spikes/permissioned-pointers/README.md) answered the first question, whether the pointers are all it takes: `Box` and `Vec` can be written with no `unsafe` code on about ten primitives, at the size and cost of the standard ones, and rustc enforces the ownership half of the discipline by itself. The pointers are not all it takes, and the questions below are the rest.

## Questions it must answer

1. **Ghost values that are not `Copy`.** Every ghost value is `Copy` today (RFC 0002, decision 10), and a proof is irrelevant, so it can be made twice. A permission must be neither. What kind of logical type it is, what its marker is, whether one may be dropped, which is a leak, and where one may appear, given that propositions are not linear.
2. **The primitives and their contracts.** Which operations the trusted layer has, and the `requires` and `ensures` of each. The spike needed eleven: allocate, free by value and through `&mut`, write, take, borrow shared and mutably, borrow a range as a slice either way, move a range, and a permission for nothing. These are contracts on code that Locus does not verify, the form that [boundary-contracts](boundary-contracts.md) defers, needed here only inside Locus's own library.
3. **What a permission is in the logic:** its address, its capacity, and what each slot holds, so that a collection's invariant and its model can speak of them. Whether one permission covers a block, as in the spike, or each slot has its own, which needs ghost collections of values that are not `Copy`.
4. **A mutable borrow of a slot.** Its `ensures` speaks of the value the borrow ends with, and it borrows a field that the collection's invariant reads, which `contracts.invariants.no-mutable-borrow` forbids outside an `open!` block.
5. **Leaving an invariant broken for good.** `Drop::drop` has only `&mut self`, and Rust does not let a type with a destructor be taken apart, so `drop`, `into_inner`, and `into_iter` each end with a value whose invariant is broken and that nothing observes again. `open!` always restores the invariant.
6. **Contracts on trait methods.** `v[i]`, `*b`, and `for x in v` go through `Index`, `Deref`, and `IntoIterator`. Without contracts on their methods a Locus `Vec` is verified inside and opaque to its users ([traits-on-logical-types](traits-on-logical-types.md)).
7. **Which part of Rust's library Locus must still understand.** Swapping two places cannot be written in safe Rust, so `mem::swap` and `mem::replace` are primitives too. Iterating a range, integer methods, slices, and `Option`'s methods are library code as well. Whether Locus's library restates them, specifies them, or treats some as part of the language.
8. **Shared ownership and interior mutability.** `Rc`, `Arc`, `Cell`, `RefCell`, and `Mutex` need permissions that several holders share and ghost state behind a runtime check. A permission with one holder does not give them.
9. **What the compiler gives `Box` alone,** such as moving out of `*b` and coercing to `Box<dyn Trait>`, which a library type cannot have.
10. **Meeting Rust crates.** A Locus `Vec` is not `std::vec::Vec`. How one becomes the other, and what `Vec` names in a `.lc` file.
11. **The soundness of the primitive layer:** the argument that its `unsafe` code keeps Rust's rules, aliasing included, whenever each `requires` holds. It is what replaces, for collections, the part of `trusted.library` that covers a collection's logical field (RFC 0002, decision 114), and it belongs with [soundness-model](soundness-model.md).
12. **Whether a program's own `unsafe` code can use the same pointers,** so that `assumed.unsafe.sound` is discharged for a function instead of assumed.

## Log

### 2026-11-09, conversation with the owner about PR #24

The owner set the direction and asked for a check of the claim behind it:

> Also we should record in RFC that Locus's own stdlib will support permissioned pointers and build the rest of the collections (say box/vector etc) using them and hence avoiding unsafe code. We will also have access to Rust's stdlib within Locus but with no proofs. In fact, can you please verify that permission pointers is all it takes to build say box or vec without unsafe?

The spike was written to check it. It ran `Box` and `Vec` with `unsafe` forbidden over a layer of eleven primitives, in a build that asserts every primitive's `requires` at run time: no assertion failed, every block was freed, and Valgrind found no error. rustc rejected a use after free, a copied permission, two mutable borrows of one slot, and a vector of `Rc` sent to another thread. It also rejected a `drop` that gives its permission away and an `into_inner` that takes the box apart, which is where questions 2 and 5 come from. Miri could not be installed, so Rust's aliasing rules were not tested. No proof was involved: the spike shows that the Rust can be written, not that Locus can verify it.

### 2026-11-16, conversation with the owner on how to build Locus

The owner moved this from a direction to planned work:

> I agree that permissioned pointers are a good idea worth bringing forward.

RFC 0002's decision 71 records it. Three points from the conversation bear on the questions above:

- **Question 1 has a direction.** A permission is not a new kind of ghost value. In the owner's words it is "a private ZST with logical data inside": a runtime struct that is not `Copy`, so that rustc keeps it to one holder, that logical code can read, and that only the trusted primitives construct (RFC 0002, decision 69). Since decision 61 it stays within verified code like every value that holds logical data.
- **Allocation that can fail.** The collections should offer forms that return an error when allocation fails, from the start, and the primitives should stay sound if an allocator unwinds: with values that are valid at every point (decision 66), an unwind leaks memory and nothing worse. Rust 1.100 requires allocators not to unwind because the assumption that they do not had become a pervasive source of unsoundness.
- **Why it is worth the work.** "Memory Safety Bugs in Rust Standard Library" (Microsoft FORGE Lab, 2026) reports soundness bugs under the safe interfaces of `std`, reached from safe code. Locus's trusted specifications of `std` inherit such bugs; verified collections would not have the first two kinds it describes. The contracts on the primitives are also what a proof needs in order to leave out a bounds check ([no-panic-claims](no-panic-claims.md)).

### 2026-11-16, conversation with the owner on how to build Locus, continued

A permission as the owner described it, a struct with logical data inside that is not `Copy`, is a sealed type in the sense of RFC 0002's decision 73, so by that rule unverified code could hold one. For an `Interval` the worst a broken assumption gives is a wrong fact. For a permission it is two holders of one piece of memory. Whether the library lets a permission into unverified hands is a question for its design, recorded as question 4 of [opaque-certified-values](opaque-certified-values.md).

### 2026-11-16, conversation with the owner on the standard library

On question 10, how a Locus collection meets Rust crates, the owner decided that the two must be able to exchange values without copying:

> Yes, we should add this restriction regardless to keep zero copy possible.

RFC 0002's decision 75 records it. Locus's `Box`, `Vec`, and `String` keep the layout and the allocator of the standard library's, and convert in constant time, through the standard library's own functions for taking such a value apart and putting it together. Each conversion is one more trusted primitive, whose contract says that the Locus value's model is the Rust value's. A hash map has no such functions, so it converts by iteration or stays Rust's, with a specification. In a Rust file `Vec` keeps meaning the standard library's; Locus's is named by its own path, and presents the same model and the same contracts, so that a proof written against one holds for the other.

### 2026-11-16, conversation with the owner on reaching the standard library

RFC 0002's decisions 81 and 83 set the stage before this design: Locus's library first provides its collections as wrappers around the standard library's, with contracts that are assumed, and is trusted to keep the values they are given. This design then replaces a wrapper with a verified collection, without changing its signatures. Two things follow for the questions above:
- question 10, how a Locus collection meets Rust crates, has its answer for the wrapper stage: the wrapper holds the standard library's type, so it converts in constant time by value and by reference. Whether a rebuilt collection can still lend itself as a `&std::vec::Vec<T>` depends on holding that type as its storage;
- the two things that `unsafe assume!` cannot do are this design's to deliver: `unsafe` code behind a proof parameter, which is how a proof removes a bounds check, and a collection that holds proofs with no unverified code touching them.

### 2026-11-23, the direction for the memory core, and what the collections are until it exists

RFC 0002's decision 119: permissions are an RFC of their own. No rule is written for them, and none is added by this entry. It records the direction, from the ninth of the ten recommendations on snapshots, models, and permissions, as a second reviewer amended them. The owner accepted the amended recommendation on 2026-11-22:

> Good - assuming spike succeeds, I think we should begin to now update PR with all the decisions that have been made across all RFCs but not yet persisted in github.

The owner had said of permissions earlier:

> I expect permissions to be a private ZST with logical data inside.

**The direction.**

- **A pointer with no authority, and a permission beside it.** The permission is a zero-sized runtime value that is not `Copy` and that holds a block's logical state. A primitive relates the state before and after: it consumes a permission and returns the next, or takes one by `&mut` with a contract on its final value. Verus's `PPtr` and `PointsTo` are the reference.
- **No new kind of value.** A permission is a sealed runtime struct with a logical field, as decision 69 has it. What it needs is a trust entry for the primitives, and so an RFC.
- **The same collections, proved instead of trusted.** Decisions 113 to 118 give Locus's collections their contents in a logical field, on trust that the library keeps the field in step with the standard library's collection (`trusted.library`). On permissions the contents would be proved. The public observers, `snap(v).elements()`, and the contracts would be the same. The representation of the snapshot would not be, and no program reads it.
- **Uniqueness is a property of live resources.** rustc keeps a value that is not `Copy` to one holder. That is never a theorem about snapshots of such values, which are logical values and can be copied: two equal snapshots of a permission do not show that there is one permission.
- **Consuming a type that implements `Drop` needs a precise construct.** This is question 5. The recommendation suggested a `dismantle` that lowering generates, private to the type's module, as the inverse of the constructor. The reviewer: whatever the construct is, it must consume the value once, suppress the destructor, transfer every field, and define what happens on unwinding.
- **A fresh allocation's identity is an unknown value, distinct from every live one.** Allocation is not a function of its arguments, which decision 44 asks of what a verified function means, so the core has to say this. References and `Box` stay transparent in snapshots (decision 102), which keeps identity out of ordinary data.

**From the recommendation, and not examined since.** The first verified method would be the first real test of RFC 0003's proof forms. No case was found in which safe unverified code that holds a sealed permission breaks it, which is question 4 of [opaque-certified-values](opaque-certified-values.md). And Verus's split into typed access, raw regions, and the right to free can come later, beneath one combined permission.

**What changes above.** Question 11 said that the soundness argument of the primitive layer replaces `trusted.library-specs` for collections. Since decision 114 that entry no longer covers a collection, and what the argument replaces is the trust in the logical field. Question 4, a mutable borrow of a slot, has its contract for the wrapper stage: `get_mut` returns the borrow and a proof that the final contents are the old ones with the slot's final value (decision 116). It is trusted there, and is to be proved here.

### 2026-11-28, generic permission and physical resource spike

At the owner's request, [spikes/perm-resources](../spikes/perm-resources/REPORT.md)
tests the non-Copy ZST direction for raw single owners, initialized-prefix
buffers, disjoint loans, interior cells, arena handles, real file operations
and a native mutex package. A separate generic audit API and finite resource
models test splitting, joining, validation and frame-preserving updates.

The representation works in the tested Rust encodings. Read-only validation
of distinct holdings remains unresolved; two shared aliases are not two tokens,
and runtime addresses cannot distinguish zero-sized holdings. A generic ghost
transition also does not establish that a physical operation occurred. The
separate [resource-algebra decision](permission-resource-algebra.md) records
these boundaries without changing the accepted trust model.

The report explicitly retains the original questions on provenance, complete
primitive contracts, multiple-loan final states, dismantling/Drop, and shared
invariants. The candidate `.lc` source is not compiled or kernel-checked. No
existing issue is closed and no decided litmus expectation changes.

### 2026-11-29, review corrections to the resource spike

Claude's disjunctive shared-validation candidate yields compatibility or
description sameness without separation evidence. The finite models support
the rule and its arena/fractional applications; see the
[follow-up](../spikes/perm-resources/REVIEW_FOLLOWUP.md). The candidate still
requires same-instance evidence and formalization; no owner adoption is recorded.

The mutex interpretation is corrected too: the direct mutation in the plain
Rust probe cannot be performed on a Locus value with the corresponding proof
field under `contracts.invariants.assignment` and the acquisition rules.
Invariants outside the protected value remain separate design work.

### 2026-11-29, adopted resource baseline and RFC 0009

The owner accepted continuing with non-Copy ZST tokens, disjunctive shared
validation and the existing proof-field invariant treatment of mutex recovery.
[RFC 0009](../design/rfcs/0009-permissions-and-resources.md) records the generic
core and inventories the next physical bridge contracts without activating them.

The remaining gates now have focused decision issues:
[physical bridges](resource-physical-bridges.md),
[several returned loans](resource-loan-composition.md), and
[owner dismantling](resource-owner-dismantling.md).
The Rust spike does not settle their logical semantics or supply kernel proofs.
