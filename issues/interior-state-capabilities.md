# Persistent interior-state observations and last-write facts

- **Kind:** decision
- **Status:** open
- **Blocks:** I14 Cell-style state reasoning, followed by RefCell and Mutex protocols

## Question

How does verified code establish that a read through a shared cell handle
returns the value most recently written, while aliases and ordinary Rust can
also hold the handle? Snapshot barriers and sealed valid payloads already
support a weaker guarantee: every read returns some valid value. They do not
identify successive observations or describe current mutable contents.

[RFC 0009 section 8](../design/rfcs/0009-permissions-and-resources.md#8-interior-state-mutexes-and-unsafe-interoperability)
sketches an external capability, readable through &Perm and updated through
&mut Perm. The owner adopted the affine resource baseline, not a complete cell
API or a shared-invariant protocol. This is the next discussion after the
iterator framing/cleanup decision.

## Candidate directions

1. Use an external authenticated non-Copy capability for the cell's current
   state. Shared handles identify the cell; every state change requires access
   to the matching capability. Read through shared capability access and update
   through exclusive access. Persistent typed content initially uses the
   StableSnapshot bound, following the memory bridge.
2. Keep only the payload's fixed invariant. This composes with ordinary std Cell
   and untracked native aliases, but provides no general last-write equation.
3. Acquire authority dynamically through a RefCell/lock-like protocol. Useful
   for shared ownership, but requires the later guard, failure and shared-
   invariant design; do not assume these protocols exist for free.

Direction 1 is the recommendation, not an adopted API. Begin with a u32 payload,
then generic Copy reads and replacement returning the old T. Replacement avoids
making the primitive drop the old payload; set and arbitrary payload destructors
need their own panic/correspondence accounting.

The owner has now requested a wrapper/spike in this direction. The candidate
[stdlib workload](../studies/cell-wrapper/README.md) and
[executed Rust report](../spikes/cell-wrapper/REPORT.md) supply it without closing
the unresolved bridge/export decisions. The Rust API uses scoped brands; the
Locus source uses explicit instance evidence and is not checked by a compiler.

## Remaining gates after the cell experiment

- Authenticate the cell-specific full content fragment and its physical bridge;
  keep explicit typed observations and the global-lookup prohibition.
- Implement conditional content storage and base instance/final-field projection
  without imposing Snapshot or Model on the runtime container.
- Decide which ordinary Rust interface to offer: proof-dependent first-class
  operations cannot be exported by dropping their identity preconditions. A
  scoped brand works in the experiment; runtime IDs or coupled ownership are
  other choices. This is not a request to weaken the existing export rule.
- Complete the Locus proof holes and check its single runtime implementation in
  both native and refined contexts. Rust/Miri success does not settle this.
- Specify retirement when the cell drops before its token and correspondence
  through set's old-value destructor. Replace is the smaller primitive.

## Requirements to resolve

- Bind the capability to this cell with an authenticated instance identity or
  a brand. Ordinary ghost state, matching an address, or generic create at a
  fresh unrelated instance is not a physical content certificate.
- State read/replace contracts over explicit frozen token observations, not a
  global location-to-content function. Retain logical strict positivity and
  the authority/fragment correspondence requirements.
- The cell's root snapshot must not silently acquire mutable contents through
  UnsafeCell. Current content comes from the capability observation; historical
  captures remain historical after writes.
- All mutation routes, including native calls, helpers, callbacks, destructors
  and unsafe interop, must respect the physical bridge. Exposing an unrestricted
  std Cell alias with set cannot preserve a capability's exact current-content
  claim. Choose whether to prohibit such exposure initially or offer a scoped
  handoff with suspension and authenticated re-observation on return.
- Keep capability construction/nonduplication, ordinary Rust ownership, moves,
  forgetting and destruction explicit. A capability is a runtime non-Copy ZST,
  not a duplicable proof or an erased meta result. No new synchronization or
  Send/Sync guarantee follows from it.
- Separate the cell protocol from RefCell's dynamic guards and lock invariants
  relating multiple objects. Those remain I15/I16; Rc/Arc remain I17.

## Acceptance target

Create a cell and matching capability, write 7 through one shared handle, then
read through another with the capability and prove the result is 7. Reject a
different cell's capability and an attempted second writer while the capability
is shared-borrowed. A saved observation remains true about the old version after
replacement, not the new state. Unrestricted native mutation must not retain a
stale current-content certificate. Forgetting the capability forfeits its access
authority. These are proposed tests, not checked Locus programs.

## Log

### 2026-11-29, next discussion after iterator policy adoption

The owner said:

> Good - mark it done and go to the next issue while pushing in background

Close the reviewed iterator policy, retain its existing validation gates, and
open I14's focused cell-capability discussion. Record alternatives and the
suggested first workload without claiming that the owner has selected this API.

### 2026-11-29, cell-wrapper workload and executable experiment

The owner said:

> Sure, let's build one such wrapper in stdlib - feel free to do a spike on it if you want to?

Added a candidate future Locus crate under studies/cell-wrapper, including
bridge schemas, wrapper bodies and shared-alias/historical-content clients.
An independent safe Rust implementation under spikes/cell-wrapper uses a scoped
brand and an affine ZST permission. It tests replacement, aliasing, native
handoff, non-observable payloads and destructor failures. The runnable unbranded
negative control shows why same-instance proof inputs cannot simply be erased
from an exported method. The report distinguishes measured Rust results from
unverified Locus obligations. No decided litmus outcome or active trust entry
changes; I14 remains open for the explicit gates above.
