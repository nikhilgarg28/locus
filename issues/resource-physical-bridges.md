# Exact contracts for physical resource bridges

- **Kind:** decision
- **Status:** open
- **Blocks:** implementing RFC 0009's memory and file bridges

## Question

Which typed allocation and IO operations should the first bridge certify, and
what do they guarantee on allocation failure, panic, destructor execution and
external interference? [RFC 0009](../design/rfcs/0009-permissions-and-resources.md)
proposes an inventory, not executable trusted declarations.

## Options

1. Begin with typed, uniquely owned allocations and explicit initialized slots;
   require uninitialized storage before freeing. Add reads, writes, take and one
   mutable element loan. Add slices and relocation after exact contracts exist.
2. Begin with a heterogeneous heap/resource map. More expressive, but requires
   layout, casts, provenance, aggregates and overlapping regions immediately.
3. Keep bespoke bridge tokens initially, and prove their later embedding into
   the generic algebra.

Every option must account for protected authoritative holdings, allocation
generation, zero-sized types, overflow and allocation failure. Generic updates
must not invent physical writes. Runtime ownership markers must retain the
owned `T`'s lifetimes and auto-trait restrictions even if `Snap<T>` does not.
IO contracts must distinguish handle validity from mutable external file state.

A returned mutable loan needs an in-loan correspondence interpretation: suspend
or escrow the lent slot, exclude competing accesses, retain unrelated frames,
and restore its description at the original loan's end. The parent description
from before the loan cannot be treated as current bytes during writes. No
ordinary ghost field may store a pending final value to bypass this obligation.
This is required for one-element access as well as multiple loans.

For sized T with the default allocator, the single-element owner should retain
only its nonnull pointer plus erased authority/ownership markers. Capacity is
statically one; it should preserve the Option niche. DST/custom-allocator layouts
are separate. PR 31 measures this representation on the current Rust target.

The owner-approved [typed-content direction](resource-stamped-contents.md) keeps
initialization independent of Snapshot and removes per-write version labels from
the minimal base. Conditional explicit typed observations initially require
StableSnapshot. Both layers still depend on protected physical authority.

## Acceptance evidence

- Native Box and Vec push/pop with exact snapshots and initialization facts.
- Failed allocation preserves caller-owned values; no authority on failure.
- A forged abstract token cannot access an existing physical allocation.
- A drop-panicking element neither produces double drop nor frees borrowed data.
- Non-Send/non-Sync and short-lived `T` remain restricted in runtime owners.
- Raw reads/writes through other fragments cannot reach a lent slot, and loan
  completion after reborrows, reference swaps and unwinding restores the right
  slot's actual final contents without reading stale authoritative descriptions.
- File duplication admits shared cursor/external mutation; close failures are
  neither silently ruled out nor reported as successful persistence.

The core theorem and unsafe boundary remain in
[permission-resource-algebra](permission-resource-algebra.md).

## Log

### 2026-11-29, permission-core RFC drafting

Split out the physical contract gate when the owner accepted the token baseline
and asked to continue. No memory or IO trust entry is activated by the draft.

### 2026-11-29, combined destructor spike

[spikes/destructor-cleanup](../spikes/destructor-cleanup/REPORT.md) uses a real
allocation descriptor retaining capacity. Its private combined bridge arranges
slice cleanup before allocation release on normal return and exiting unwind.
The negative control demonstrates the leak when the two operations are called
sequentially without that guard. These Rust tests do not implement the logical
correspondence theorem, exceptional proof contexts or resource authenticity.

The candidate interfaces also distinguish operational retirement from token
emptiness. Abandonment can produce an empty permission without freeing memory,
so those snapshots alone cannot encode a physical release certificate. Logical
release receipts, if needed, require an explicit observation/event design.

### 2026-11-29, PR 31 shape/content and single-element descriptor

The extended spike removes the runtime capacity word from Owned<T> for sized T,
constructing a temporary descriptor when it calls the existing destruction bridge.
Owned<u32>, Option<Owned<u32>>, and their tested zero-sized counterparts occupy
one machine word. Pinning, panic cleanup and lifetime rejection tests still pass.
The base/content candidate API and its immutable-history obligations are tracked
in resource-stamped-contents; no physical correspondence theorem is claimed.

### 2026-11-29, minimal base and explicit typed content

The owner approved unconditional shape/authority with conditional explicit typed
content, without a global lookup or per-write stamps. The replacement spike
exercises bound-free carriers and earlier frozen function environments. Full
bridge contracts, conditional correspondence and native proof checking remain
open. No active trust entry is added.
