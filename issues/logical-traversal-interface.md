# Proof-carrying logical traversal interface

- **Kind:** decision
- **Status:** open
- **Blocks:** The public helper interface for I22's recursive callbacks through Seq
- **Rules:** `logic.fn.total`, `logic.types.positive`

## Question

I22 adopts proof-carrying traversal as the explicit route to recursion inside
a callback. Which ordinary library interface should expose an element together
with evidence that it belongs, by `===`, to this particular input sequence?
The name `map_members` and its dependent proof-parameter signature remain
illustrative. This issue does not reopen same-function descent or authorize
trust in a traversal's name.

## Options

- A `map_members` method whose callback accepts an element and a membership
  proof. Check how the callback's proof parameter refers to the method's input,
  and prove membership transport through recursive traversal.
- An `attach` operation producing elements with their membership evidence,
  followed by ordinary `map`. Specify the logical record/proof-field interface
  within the existing restrictions on dependency in types.

Either implementation must be ordinary checked logic. Its evidence, together
with the enclosing constructor, must elaborate to the appropriate structural
induction hypothesis. A callback on the original parent remains rejected.
Automatic rewriting of plain `map` is a later ergonomic layer using a proved
equation; it is not required to decide the explicit library interface.

## Acceptance test

`logical-layer/recursive-child-callback.open.lc` records the target spelling.
Implement the chosen helper and prove its membership and mapping laws, then
check a tree size/observer through `Seq<Tree>`. No assumed size theorem may
justify the very size function being defined. The nested-inductive and kernel
elaboration work is tracked in [I22](mutual-recursion.md).

## Log

### 2026-11-30, I22 adopted with explicit traversal interface still provisional

The owner adopted local measures checked across successive occurrences of the
same function, with proof-carrying traversal and an eventual checked rewrite
for ordinary map. The existing proposal explicitly left the helper spelling
and callback interface provisional. Recorded that remaining choice separately
so its open source example does not claim a decided or implemented library API.
