# Collection capacity and recoverable failure contracts

- **Kind:** design
- **Status:** open
- **Blocks:** I19 capacity observations and allocation/failure contracts

## Direction settled; exact contracts remain open

Treat this as library observation and contract work using existing snapshots,
models, refinements and meta results. Preserve the destruction and dismantling
decisions in RFC 0009 and their implementation gates. No new language effect
mechanism, implicit observation bounds or active trust entry is adopted here.

A vector's model remains its contents. Capacity belongs to a storage observation
and may be exposed by a pure logical observer of a sufficiently informative
snapshot. Native permissioned storage already needs a base descriptor. A Rust
Vec adapter may expose capacity through its designated snapshot and let a wrapper
read that observation. This requires specifying that designation, not allowing
users to override Snapshot. If raw storage is inside Opaque, its Unit snapshot
cannot supply capacity: the wrapper needs a different supported representation
or a maintained logical storage description with a correspondence obligation.
An extra maintained capacity field is not inherently required.

Keep runtime Vec<T> and its ordinary methods usable for arbitrary T. Shape facts
must not require element Model/Snapshot evidence; typed content observations
remain conditional. The exact base observation API must not accidentally require
Snap<Vec<T>> when that full snapshot depends on unavailable element evidence.
Model already implies Snapshot. Neither implicit declaration bounds nor
?Model/?Snapshot syntax is adopted.

## Initial contract inventory

- capacity: returns the current capacity, at least the length.
- reserve(additional): on normal return, preserve contents and provide capacity
  at least entry length plus additional. The argument is not a target capacity.
- try_reserve(additional): success supplies the reservation guarantee; Err is a
  normal return and preserves contents and validity. Stronger claims about
  unchanged capacity/allocation identity on failure need independent support.
- push: normal return appends the input. Specify the no-growth path with spare
  entry capacity separately from a general effect claim about allocating calls.

Use the ordinary runtime methods with conditional meta contracts, not new
_checked twins. State equations do not prove that no allocation happened during
a call. General no-allocation/no-panic checking remains separate work, including
[no-panic claims](no-panic-claims.md); this issue does not choose an effect syntax.
Normal-return contracts do not promise termination or rule out allocator aborts.

For native implementations, attempt fallible allocation before destructive
relocation while the old storage is intact. An error should grant no allocation
authority and retain caller-owned values. Reserve's exact failure guarantee and
the bridge's unwind behavior must be audited, not inferred from its name.
Allocation inside edit/acquisition has the existing abort-on-escaping-unwind
policy; it is not a rollback mechanism.

## Validation and reconciliation

Write exact signatures and justified adapter/native proofs before claiming a
verified library. Cover zero-sized elements, usize and byte-layout overflow,
capacity greater than the request, spare-capacity pushes, recoverable failure,
and vectors of closures/foreign values. Preserve element framing requirements
when making snapshot/content preservation claims. Bulk operations with iterators,
callbacks, comparison, hashing, cloning or drops need their own contracts.

Reconcile the older stdlib study's target-capacity reserve helper and its
Opaque-plus-contents wrapper with this API. Those sources are historical, not
checked Locus implementations. Existing physical-bridge and native-drop issues
retain allocation layout, relocation, destruction and trust obligations.

## Log

### 2026-11-30, owner narrows I19 to library observations and contracts

The owner asked whether a logical capacity function could simply read the inner
vector's snapshot, and whether this was a library modeling question or a language
change. The discussion confirmed the snapshot route when its representation
includes capacity, preserving a contents-only model and the opaque barrier.
The owner agreed:

> Yep sounds good

The subsequent generic-bound discussion retained unrestricted runtime collection
declarations and adopted automatic structural models with explicit precedence,
recorded in model-capture-and-trait-observations. I19's direction is settled;
exact library signatures, designations and proof/implementation validation remain
open. No new effect machinery or active trust was added.
