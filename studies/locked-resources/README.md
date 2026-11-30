# Locked resources: candidate Locus workload

This future crate investigates I16: put a buffer and its resource authority in
one payload with a proof field, then protect that payload with an ordinary
Mutex. Clients retain authenticated lower-bound fragments. Updating the buffer
and authority together uses the adopted `edit!` construct.

**No Locus compiler has checked these sources.** Proof holes, proposed library
interfaces and concurrency gates are explicit. This is not a decided litmus
suite, an activated trust entry, or a working standard-library crate. The
independent [Rust experiment](../../spikes/locked-resources/REPORT.md) does not
implement these modules. It materializes resource descriptions for testing.

## Source map

| File | Purpose |
|---|---|
| [bounds.lc](src/bounds.lc) | Concrete first-order resource algebra; open kernel proofs of laws and updates |
| [state.lc](src/state.lc) | Bound-free runtime owner, shape invariant, append with update/split, fragment validation |
| [bridge.lc](src/bridge.lc) | Proposed Mutex/Condvar projection and recovery schemas, with remaining obligations |
| [clients.lc](src/clients.lc) | Critical-section producer, wait loop, validated read |
| [threaded-driver.open.lc](cases/threaded-driver.open.lc) | Scoped-thread target, pending closure/spawn contracts |
| [rejections.lc](cases/rejections.lc) | Intended rejection obligations, not compiler results |

[PROGRAMS.md](PROGRAMS.md) includes every source with its explanatory comments.
The Cargo manifest preserves the intended crate layout; ordinary Cargo cannot
compile a `.lc` root. `python3 studies/check_layout.py` checks paths only.

## Observation and authority

`BufferState<T>` has no Model or Snapshot bound on its declaration. Its shape
invariant connects a logical length to a resource authority, independently of
element contents. A buffer of foreign values or closures must still work at
this base layer. Exact element observations need the separate typed-content
bridge and its conditional bounds; an index-range proof alone says nothing
about which value occupies that index.

A handle contains a real non-Copy token, not a meta result. Its description is
logical. The shared-validation theorem supplies compatibility OR sameness;
the authority and fragment constructors rule out sameness. There is no mutable
global function from an instance to its current payload. A saved observation
is historical and a token never substitutes for access to a live buffer.

The proof-dependent read is `pub(locus)` and the handle's invariant-read index
is private. Signatures name internal fields inside propositions; callers can
pass the returned identity evidence without unfolding it. Public observer
naming and the general same-instance interface still need elaboration. The Rust experiment's runtime
identity check is not a proof that erasing the proof parameter is safe.

## Open gates

- Kernel-check the resource laws over all Nat values and the update lemmas.
- Complete base Buffer shape contracts, in-place permission operations, field
  projections and `edit!` elaboration; none is assumed from a Rust test.
- Register designated guard observations and conditional evidence on the actual
  std methods. Ordinary guard capture must execute no user Deref.
- Connect acquisition, reborrows, cleanup, poison and Condvar handoff to the
  precise resource and snapshot semantics. Owning guards are not `final!` operands.
- Justify physical capability Send/Sync separately from erased descriptions;
  establish resource adequacy under threads and mutex memory visibility.
- Supply thread/closure contracts and prove preservation on every supported
  outcome. VISION's concurrency scope is not changed by this workload.

I16 remains [open](../../issues/shared-lock-invariants.md). The study recommends
the packaged-state direction without settling a general invariant-opening or
atomic-concurrency protocol.
