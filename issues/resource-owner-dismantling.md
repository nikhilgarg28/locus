# Consuming permission owners with Drop

- **Kind:** decision
- **Status:** open
- **Blocks:** verified native Box::into_inner, consuming iterators and owner destruction
- **Rules:** `contracts.invariants.observed`, `contracts.slots.local`

## Question

What operation may transfer the fields of a consumed Drop owner, and how is
terminal destruction through `Drop::drop(&mut self)` justified?

## Options

1. A private generated dismantling operation consumes the owner, suppresses its
   outer destructor exactly once, and transfers every field with entry equations.
   Transfer runs no user code; unwinding after transfer drops the returned fields
   normally. It cannot bypass pinning. This supports consuming methods, but does
   not itself give ownership to a Drop implementation receiving `&mut self`.
2. Give every owner a valid empty/tombstone state. Destructor code replaces the
   whole value by that state, then consumes the transferred fields. Check how
   ordinary field drop and recursive outer Drop are avoided without new trust.
3. Add a narrowly defined terminal destruction phase with explicit observation
   and unwind restrictions. This changes more of the invariant semantics.

The first option is the consuming-method proposal in
[RFC 0009](../design/rfcs/0009-permissions-and-resources.md); the destructor
choice is still open. `take_out` requires restoring its slot and cannot be used
as an undocumented terminal destruction construct.

## Acceptance evidence

`litmus/resources/dismantle-owner.open.lc` names the required behavior. Test
into_inner, into_iter, a panicking element destructor, forgotten tokens,
active loans, Pin, exactly-once outer Drop suppression and field drop order.
An entry proof about transferred fields must not remain true of mutated fields
merely because their old enclosing owner was valid.

## Log

### 2026-11-29, permission-core RFC drafting

Separated consuming ownership from Drop's borrowed receiver. No new dismantle
syntax, primitive or trust entry is adopted by the token-baseline decision.
