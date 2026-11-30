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

## Proposed first scope, not yet adopted

Begin with designated contracts on the actual std Rc/Arc operations. Distinguish
cloning a handle from cloning T: handle clone shares an allocation and requires
no T: Clone. Observe the payload under the existing capture/Model bounds and
readability rules. StableSnapshot supplies the appropriate shared-observation
stability; type validity alone is not an exact-content equation.

Cover creation, shared access, handle clone, drop/forget, get_mut and try_unwrap.
Record Weak creation/upgrade/drop and copy-on-write make_mut explicitly rather
than assuming they follow from the first set. Do not infer uniqueness from a
reference-count query: it must come from an operation's successful contract,
with its actual conditions on strong and weak ownership and threading.

## Options

1. Designate std Rc/Arc contracts first, with exact proposed trust obligations;
   implement native equivalents later using a separate counted-resource protocol.
2. Build native Rc first, then Arc with a justified atomic protocol, before
   offering certified standard-compatible operations. More implementation work
   and earlier exposure to reclamation and reference-count edge cases.
3. Limit the first version to immutable payload observations and handle clone;
   postpone uniqueness recovery and Weak. Smaller surface, weaker interop.

## Reviewed comparison policy and validation

The discussion converged on retaining truthful independent method readings,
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

The operation discussion also distinguishes identity from content bounds,
readable-at-the-same-time agreement under StableSnapshot, make_mut's reuse,
move-with-Weak and clone paths, useful failure facts, Weak's empty state and
untracked uniqueness. For Arc, contracts describe the path taken, not one
predicted from an earlier reference-count query. Reconciliation of these exact
contracts and the proposed allocation-identity observation remains separate
from this narrow equality experiment.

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
