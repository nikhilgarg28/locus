# Dynamic borrow guards for RefCell-style access

- **Kind:** decision
- **Status:** open
- **Blocks:** I15 refined RefCell operations and temporary capability acquisition; I16 lock/shared invariants follow

## Question

How does a successful runtime borrow check grant authenticated temporary access,
and what survives release, failure, forgetting or unwinding? I14's Cell wrapper
requires the caller to supply a permission. RefCell stores its access state
internally and returns a guard after checking it, so shared aliases can acquire
access without already owning an external token.

## Existing foundations

- A sealed payload's own proof fields remain valid under existing mutation,
  acquisition and edit rules. The guard does not license a broken T merely
  because its destructor might eventually run.
- RefCell's root snapshot remains a barrier to its mutable payload. An active
  guard may expose a frozen observation of the value it currently protects.
- Base storage and destruction must work for all T; persistent exact content
  observations retain their required StableSnapshot evidence.
- Real borrow ownership, access endpoints and cleanup matter. No logical fact
  may assume a guard's Drop ran after mem::forget.

## Options for discussion

1. **Start with native-shaped guarded access.** Refine try_borrow and
   try_borrow_mut. Success produces a lifetime-bound shared/exclusive guard;
   failure grants no access. State exactly what the guard reads and what its
   mutable final-value relation means. Initially preserve payload validity and
   facts justified during that acquisition, without promising exact continuity
   between separate acquisitions that other aliases may mutate between.
2. **Add a shared invariant protocol immediately.** Acquisition opens a declared
   relation and release restores it, potentially relating the payload to other
   resources. This requires an explicit restoration rule and treatment of
   forgetting/unwind; it must not be assumed to follow from native Drop.
3. **Keep native RefCell opaque for now.** Sealed payloads still carry their own
   proofs, but no general mutable-state observation contract is offered.

Option 1 is the suggested next step, not an adopted decision. I16 covers broader
lock invariants and concurrency; this issue first targets a single-threaded gate.

## Acceptance questions

- Repeated shared borrows coexist; a conflicting exclusive attempt fails.
- A mutable guard writes, then a subsequent successful acquisition sees a valid
  value. Exact last-write reasoning needs evidence excluding intervening writes.
- A callback holding another alias can attempt a reentrant borrow; success and
  failure must follow the real borrow state, not assumed lexical non-reentrancy.
- Dropping a guard releases its runtime borrow. Forgetting a read guard leaves
  its read borrow outstanding; forgetting a write guard blocks ordinary checked
  reads and writes. Exclusive owner access/consumption is a separate native path.
- Unwind runs actual reachable cleanup and preserves the payload's invariant;
  it supplies no normal-return proof. A leaked guard cannot discharge an owed
  restoration merely by having no remaining textual use.
- Guard mapping/splitting, destruction ordering and stable observation endpoints
  must be accounted for before exposing these wider native APIs.

## Log

### 2026-11-29, next issue after I14 cell capability adoption

The owner asked to mark I14 settled and move on. Open the next discussion with
the distinction between external permission and dynamically acquired guard.
No guard protocol, shared invariant rule, trusted declaration or decided litmus
outcome is added by this issue.
