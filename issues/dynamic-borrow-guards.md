# Dynamic borrow guards for RefCell-style access

- **Kind:** decision
- **Status:** closed
- **Closed by:** the owner
- **Blocks:** I15 refined RefCell operations and temporary capability acquisition; I16 lock/shared invariants follow

## Adopted first version

I15 is settled for design, following the owner's agreement with the first
version and the subsequent reviewed qualifications. It does not declare a
verified RefCell implementation complete. The remaining contract, lowering and
spike work is tracked in [guard validation](refcell-guard-validation.md).
RFC 0009 remains proposed, and no active trust entry changes.

- Designate Snapshot support for `Ref<'a,T>` and `RefMut<'a,T>` so their snapshot
  is `Snap<T>` under the required observation bound. Capture observes the payload
  without executing Deref or DerefMut. This designation does not extend to
  arbitrary Deref implementations. Model support forwards to the payload's
  Model when available, without putting a Model bound on runtime guards.
- Capture still requires readable access. A mutable reborrow can suspend
  observation of its guard. Persistent shared observations require StableSnapshot.
- Give the actual library Deref/DerefMut implementations contracts relating
  returned references to the protected payload. Mutable reborrows use existing
  logical loan identities and endpoints, including derived loans and cleanup.
  `final!(r)` names a mutable-reference binding; no direct final!(guard) form for
  an owning RefMut is introduced.
- Simple `*guard = value` uses an implicit runtime DerefMut call and temporary
  reborrow. After normal statement completion, its contract and the endpoint
  rule connect the guard's observation to the assigned value's saved observation.
  Explicit `let r = &mut *guard` is needed only to name a longer-lived reborrow.
- A shared guard preserves its payload observation under StableSnapshot. An
  exclusive guard permits changes through its own access/descendants; current
  facts follow those operations' contracts and framing, not an immutable reading.
- Separate acquisitions have no automatic continuity. Exclusive get_mut and
  owning into_inner enable ordinary reference/value reasoning, but a Unit cell
  snapshot cannot restore previously lost facts or identify the retrieved value.
- Keep the payload's own validity under existing rules. Successful dynamic
  checks grant access, not permission to break T and repair it in a destructor.
- Borrow conflict may panic in borrow/borrow_mut; this first version supplies no
  evidence proving their checks succeed. Recommend try_borrow/try_borrow_mut and
  handling the error. This is no permanent ban on stronger panic-freedom evidence.
- Dropping releases the actual guard's runtime borrow; forgetting does not.
  Ending usable access is not the same event as releasing the dynamic borrow.
  No normal-return certificate follows from an unwind.

For a non-Copy assigned value, save its observation before moving it:

```locus
let expected = snap!(value);
*guard = value;
let kept: @(snap!(guard) === expected) = _;
```

This is an uncompiled acceptance target under the required stable-observation
and framing evidence. Assignment includes dropping the old payload. If that
destructor panics, the normal-completion equation above is not delivered. The
temporary endpoint is determined from the actual borrow facts; this example
does not make every implicit reborrow end at a fixed syntactic point.

Guard projections and splitting are follow-up work. Broader invariants relating
the payload to other objects/resources move to [I16](shared-lock-invariants.md).

## Original question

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

## Options considered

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

Option 1 is adopted with the qualifications above. I16 covers broader lock
invariants and concurrency; this issue first targets a single-threaded gate.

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

### 2026-11-29, first version agreed after review

The owner agreed to the initial scope:

> I agree with this first version. Separating the payload's own validity, which existing rules already enforce, from invariants relating the payload to other objects, which belong with I16's lock invariants, is the right line.

The follow-up review accepted the mutable-reference-only final form, qualified
continuity and the absence of an unconditional no-panic guarantee. The owner
then asked:

> Looks like claude agrees - should we mark it done or are there follow ups to resolve/spike etc

Close I15's policy choice and retain exact contracts, designated capture metadata,
temporary reborrow lowering, failure/forget tests and proof validation separately.
Simple assignment keeps the ordinary normal-completion and old-destructor
boundary. No Rust or Locus execution result is claimed by recording this choice.
