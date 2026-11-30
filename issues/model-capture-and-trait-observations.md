# Model-default capture and trait observation reconciliation

- **Kind:** design
- **Status:** open
- **Blocks:** coordinated migration of approved model capture, closed snapshots and model-grounded trait contracts
- **Rules:** `models.observation`, `models.default`, `models.capture.fields`, `models.capture.methods`, `models.total`, `traits.equivalence`

## Approved direction and written mismatch

The owner has adopted the [canonical model-capture design](../design/model-capture.md),
recorded by RFC 0002 decision 129. Model-default capture has no snapshot fallback.
Explicit `snap!` and `model!` select supported places and loan-final observations.
Generated snapshots are closed, bounded machine snapshots expose named logical
operations and fixed sameness `==`, and model-side derives use
`#[model(derive(...))]`. Standard comparison, clone and hash contracts use models;
Borrow projections, permissions and stability remain snapshot-level.

The 30 November follow-up makes structural Model generation automatic for
eligible Locus-defined types. Explicit Model derives/implementations take
precedence; this does not introduce overlapping blanket impls, snapshot fallback
or universal Unit models. Field-model evidence remains conditional, and runtime
type declarations stay unrestricted. A separate opt-out marker/default-bound
system was not adopted.

Vision commitment 5, RFC 0008, the current `spec/models.md` and many decided
examples still describe the preceding snapshot-default design. The decision is
settled; this issue tracks its complete, reviewable migration. Do not treat the
older text as evidence that the choice remains open, and do not claim that a
cross-reference has already reconciled the specification.

## Required rule and RFC reconciliation

- **Vision and RFC 0001:** protected snapshot identities and certificate
  registration; `snap!`/`model!`/`final!` observation elaboration; source type
  retention; model bounds and relation supertraits; conditional derive emission.
- **RFCs 0002/0005 and capture/core rules:** model-default with no fallback;
  after-capture ordinary projections versus explicit structural field paths;
  cuts, barriers, validity and historical model equations; proof-only final
  values; totality and hypothetical snapshots.
- **RFC 0004 and primitive arithmetic:** preserve Rust's runtime semantics while
  replacing mathematical integer snapshots with bounded logical representations.
  Specify conversions, fixed sameness `==`, and named total machine operations.
- **RFCs 0006/0007:** conditional Model evidence and independent logical derives;
  equality/order aligned to model relations; model-preserving Clone; Hash traces
  over models; unchanged snapshot Borrow projection and compatibility laws.
  Remove the earlier snapshot-domain EqOf direction from the migrated aligned
  interfaces; do not silently reuse it with a different domain.
- **RFC 0008 and collections:** closed structural snapshots; views/models as
  public abstraction; Seq of element models; runtime-map model policies based
  on model Equiv; exact capacity/layout/permission observers remain explicit.
- Keep the existing runtime-only Rust interface, native validity, erasure and
  export boundaries. No runtime container declaration gains a Model bound.
- Complete registered native trait method inventories, including overrides.
  Deriving native and logical bodies does not itself prove their correspondence.
- Reconcile automatic structural model generation and explicit precedence with
  conditional generic evidence, helper attributes and crate metadata. Do not
  introduce competing models based on the caller's checking context. Partial
  coverage by a generic handwritten impl needs a concrete coherence design.

## Expectation inventory before changing decided examples

The following are confirmed classes, not a completed per-file audit. Produce a
full table with each old rule/outcome, proposed source and new outcome before
normative migration; keep a rejected or accepted neighbor where it explains the
boundary. Use the `expectation-change` label for changed decided expectations.

| Existing example/class | Required treatment |
|---|---|
| `litmus/snapshots/capture-sibling.accept.lc` | Original unqualified `p.right` captures an unavailable parent model; rewrite explicit field observation to retain the capability. It is still an expectation change. |
| `litmus/models/integer-snapshots-are-one-type.accept.lc` | Original cross-width snapshot equality and passing integer snapshots to Nat arithmetic no longer type-check. Explicit model conversion gives a new accepted counterpart. |
| `litmus/models/default-model-is-the-snapshot.accept.lc` | Re-audit under automatic structural models: lack of an explicit impl no longer proves capture unavailable. Preserve no snapshot fallback; use a genuinely unsupported constituent or unavailable evidence for the missing-model rejection. |
| Ordinary field captures in logical code | Check model availability and whether the intended observation is the parent model's field or the selected runtime field's model/snapshot. |
| `snap(...)` intrinsic occurrences | Migrate recognized observation forms to `snap!(...)`, not arbitrary user functions or textual matches. Add explicit model checkpoints where needed. |
| Integer snapshot arithmetic/order, including fields | Use named machine operations, `as_nat`/`as_int`, or mathematical observers. Homogeneous fixed `==` remains available for NatN/IntN; cross-width equality still requires conversion. |
| Snapshot methods or trait implementations | Reject user additions to reserved snapshot identities; migrate legitimate observers to free logic functions or ordinary model types. Compiler/library designated operations remain explicit. |
| Automatic/explicit Model generation and runtime derives | Explicit model selection takes precedence; one generated type/mapping when applicable; separate helper requests logical derives; native derives stay native without Model; certificates are conditional and checked. |
| Generic/recursive/associated captures | Distinguish unavailable snapshots from missing models, preserve native declaration validity, and do not recover data omitted by cuts. |
| Equality, hash/order, clone and collection contracts | Select model versus snapshot deliberately; preserve exact native method correspondence and the correct key policy. |
| Final observations and mutation examples | Select model/snapshot before elaborating the loan end; preserve pending-term restrictions and I01 acquisition/unwind policy. |
| Diagnostics | Explain missing Model versus Snapshot, inaccessible fields/cuts, forbidden snapshot impls and unavailable whole-parent observations. |

The earlier missing-model outcome inventory is superseded where automatic
derivation now succeeds. Validate explicit configured derives, custom impls,
unsupported fields, absent generic evidence and recursive/associated types.
Automatic generation adds no relation implementations or native certificates.

## Implementation gates and validation

Validate cut-aware model derivation, generic associated model evidence,
proof-dependent model fields, and closure/foreign-type boundaries without
weakening decided runtime compatibility. Capture must retain the historical
snapshot equation; primitive and collection lemmas establish range facts rather
than automatic extraction from arbitrary model bodies. Specify the remaining
float and target-width inventory.

The [paired ergonomics study](../studies/capture-ergonomics/REPORT.md) remains
historical. It used Nat/Int snapshots and therefore did not measure the new
conversion cost in representation proofs. Keep its original source and evidence;
new validation must identify which chosen-design paths it actually checks.

## Log

### 2026-11-28, owner asks about the missing capture reconciliation

The owner asked:

> I thought we had decided to switch back to model based capture as the default.
> If so, should eq and other traits be defined for snapshot equality or models?
> What about clone?

The branch still states snapshot-default capture. Recorded the later model
direction and missing reconciliation explicitly, without rewriting that rule
as a side effect of publishing StableSnapshot. The trait-domain recommendations
are to be made explicit in the continuing design discussion.

### 2026-11-28, comparative capture ergonomics spike

The owner reopened the choice between model-default capture and snapshot-default
with postfix `#` for models, and requested a spike. Fourteen paired workload
modules and executable encoding/counterexample probes are recorded in
[capture ergonomics](../studies/capture-ergonomics/REPORT.md). The comparison
holds model-grounded trait contracts constant and makes no default decision.
The remaining owner choices are in
[capture-default-ergonomics](capture-default-ergonomics.md).

### 2026-11-28, owner approves the revised one-pager and derive separation

The owner chose model-default, approved restricted non-executing field paths
and `model!`, retained closed snapshots, and selected separate model-side derives
using `#[model(derive(...))]`. Named arithmetic/comparison functions on bounded
integer snapshots are logical library operations; arithmetic/ordering operators
remain absent. The final addition makes their fixed `==` identical to `===`.

Recorded the approved design and the known migration categories without changing
existing spec rules or decided litmus outcomes. The full inventory and coordinated
migration above remain open work; the default itself is no longer undecided.

### 2026-11-30, owner adopts automatic structural models with explicit precedence

After discussing I19 capacity and generic observation bounds, the owner accepted
keeping runtime collections unrestricted and generating structural models for
eligible Locus-defined types. On the proposed opt-out, the owner said:

> I think the answer can just be that if users override (via derive/impl), that impl takes precedence over built in one.

and requested recording the decision and moving to the next issue. Updated the
canonical record: explicit derives/impls replace the automatic model choice;
conditional constituent evidence, closed snapshots, no snapshot/Unit fallback
and separate logical relation derives remain. No separate opt-out syntax or
implicit Model bounds were adopted. Re-audit prior missing-model examples before
the normative migration; no decided litmus outcome is changed here.
