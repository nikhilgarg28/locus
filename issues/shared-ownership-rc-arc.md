# Shared ownership through Rc, Arc and Weak

- **Kind:** decision
- **Status:** open
- **Blocks:** I17 certified shared ownership and native reference-counted owners

## Question

Which contracts should Locus first provide for standard Rc/Arc, and what
additional resource protocol is required to build verified native equivalents?
The [standard library](standard-library.md) already records transparent payload
observations for Rc/Arc and an opaque Weak direction. This issue completes their
ownership and operation contracts; it does not silently reverse those choices.

[I16](shared-lock-invariants.md) settles packaged protected state as its first
architecture. It does not prove reference counting, atomic last-owner selection,
Weak upgrade, or allocation reclamation. The Rust mutex spike uses standard Arc
without implementing or verifying its internals.

## Adopted first direction; exact contracts remain open

The owner accepted the reviewed I17 direction after the equality-bundle spike.
Specify the actual std Rc/Arc operations first; native implementations and their
counted-resource/reclamation proofs follow later. The policy is settled, while
this issue remains open for exact contracts, observation reconciliation and
their trust obligations. No further spike of the equality policy is needed.

The first operation design records the following guarantees and limits:

- **Observation:** expose allocation identity separately from payload observation.
  Identity facts work for every T through an interface without Snapshot/Model
  bounds. Under the observation bounds, the designated handle snapshot contains
  identity and the payload snapshot; its model is the payload's model. Identity
  is fresh logical allocation identity, not an address, and counts are excluded.
  ptr_eq's certificate compares this identity; it does not compare models.
  This enriches the earlier transparent-payload snapshot direction; reconcile
  it explicitly before changing the normative rules or decided examples.
- **Handle clone and agreement:** cloning an Rc/Arc shares the allocation and
  requires no T: Clone. Whole-snapshot preservation requires StableSnapshot and
  the applicable framing/readability conditions. Agreement concerns live handles
  readable at the same time, not arbitrary historical observations of an
  allocation that may since have become unique and changed.
- **Uniqueness:** do not track counts or infer success from a count query in the
  first version. Successful get_mut grants the actual unique mutable access,
  with entry and final-value relations for the returned mutable reference.
  Preserve the native restrictions, including weak ownership. Existing loan
  endpoints and framing determine what can be observed afterwards.
- **Failure and extraction:** get_mut's None leaves the handle unchanged;
  try_unwrap's Err returns the original handle and identity. Content equations
  retain their stability/framing premises. Successful try_unwrap returns the
  payload and can coexist with outstanding weak handles. into_inner needs its
  own success/None contract because it consumes the handle; it is not an alias
  for try_unwrap's contract.
- **make_mut:** distinguish reuse, moving to a new allocation when only weak
  aliases remain, and cloning when another strong owner exists. Reuse and move
  preserve the entry payload under the required observation/framing premises;
  the clone path uses T's certified model-preserving clone, not an assumed
  whole-snapshot equation. The returned reference's final value determines the
  handle's later payload. Old weak handles in the move case cannot upgrade.
  Other strong handles in the clone case keep the old allocation. For Arc,
  describe the path actually taken, not one predicted from earlier counts.
- **Weak:** distinguish Empty from Allocation(id); a successful upgrade returns
  a strong handle at that identity. Weak carries no current payload observation.
  Failure grants no live payload access.
- **Drop, forget and threads:** preserve Rust's cleanup effects and ordinary
  framing; forgetting/cycles may leak and no liveness is promised. Rc remains
  non-Send/non-Sync. For the default allocator, Arc<T> is Send and Sync under
  T: Send + Sync; retain native allocator bounds for allocator-parameterized
  forms. Atomic reclamation must be justified by the designated bridge. The
  agreement law does not give observations through RefCell/UnsafeCell barriers.

## Alternatives considered

1. Designate std Rc/Arc contracts first, with exact proposed trust obligations;
   implement native equivalents later using a separate counted-resource protocol.
2. Build native Rc first, then Arc with a justified atomic protocol, before
   offering certified standard-compatible operations. More implementation work
   and earlier exposure to reclamation and reference-count edge cases.
3. Limit the first version to immutable payload observations and handle clone;
   postpone uniqueness recovery and Weak. Smaller surface, weaker interop.

## Adopted comparison policy and remaining validation

The adopted policy retains truthful independent method readings,
while strengthening the certified PartialEq<Self> bundle used by generic
library contracts. Its registration covers native Eq for the type and relevant
fundamental wrappers under the candidate's prerequisites. Native Eq can change
Rc/Arc dispatch without establishing logical reflexivity. Blanket lifting cannot
be made safe by withdrawing an instance only after generic checking.

The [focused equality spike](../spikes/equality-bundles/REPORT.md) reproduces the
dispatch and orphan/coherence cases and tests a finite registration model.
[Equality registration](equality-bundle-registration.md) keeps actual metadata,
proof encoding and import/checker adequacy open. These are not demonstrated by
passing Rust probes. The policy's family-wide cost, including Local<T> with
Eq for Box<Local<u8>>, is recorded there.

Reconciliation of the operation contracts and allocation-identity observation
remains separate from this narrow equality experiment. Start real registration
validation with standard blanket implementations and compiler metadata, as
ordered in the linked gate.

## Questions and acceptance cases

- What does handle clone preserve: payload observation, allocation identity,
  access rights? Which of these is exposed to clients?
- How does successful get_mut provide unique mutable access, and how does its
  reborrow update later observations without stale facts on aliases?
- What does try_unwrap return on both outcomes? Retain native restrictions and
  account for surviving weak references and later upgrade failure.
- How do Weak and make_mut interact with identity, clone behavior and dropping
  the payload separately from releasing the allocation?
- How are cycles, forgotten handles, panic in T's destructor, count overflow,
  zero-sized values and non-static payloads represented? Do not promise liveness
  or collection of cycles.
- Rc remains non-Send/non-Sync. Arc's supported payload bounds and memory-ordering
  obligations are independent of Mutex's ability to protect Send-only state.
- Separate verified use of a trusted standard implementation from a proof of a
  native counting/reclamation implementation. Neither erased logical values nor
  generic Resource algebra by itself establishes a concurrent implementation.

## Log

### 2026-11-29, next discussion after I16 architecture

The owner accepted the reviewed I16 direction and asked whether to spike again
or move on. Record its remaining contract/adequacy work there and introduce I17
as the next discussion. No option or new Rc/Arc trust entry is adopted yet.

### 2026-11-29, equality bundle review and registration spike

The owner requested a spike after the review found that native Eq on fundamental
wrappers can change Rc/Arc equality. Record the corrected family-wide candidate
and [its evidence](../spikes/equality-bundles/REPORT.md), including the extra
Local<T>/Box<Local<u8>> test. Ordinary Rust acceptance is independent of bundle
registration. Method readings remain usable when a bundle is withheld. The
full checker, standard blanket implementation coverage and metadata mechanism
remain [open](equality-bundle-registration.md). I17 is not closed by these tests,
and no active library trust or decided snapshot expectation changes.

### 2026-11-29, owner accepts I17 policy after the spike

> Yep. Claude seems to agree

The owner supplied the converged review: keep the operation/equality direction,
run no further policy spike, and begin real validation with the std blanket
implementations. Record the first direction as adopted. Keep exact operation
contracts, the allocation-identity migration, designated trust and native
counting/reclamation work open here. The equality checker remains open in
[its own gate](equality-bundle-registration.md), ordered as std metadata and
blanket matching, downstream metadata extraction, then kernel-checked laws.
This records the design choice without claiming the future checker exists or
activating any new trusted fact.
