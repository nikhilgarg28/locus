# Model-default capture and trait observation reconciliation

- **Kind:** design
- **Status:** open
- **Blocks:** reconciling the owner's model-default direction with RFC 0008 and fixing the public observation domains of law traits
- **Rules:** `models.observation`, `models.default`, `models.capture.fields`, `models.capture.methods`, `models.total`, `traits.equivalence`

## Mismatch to reconcile

RFC 0008 and `spec/models.md` currently specify snapshot-default capture with
explicit library views. In the later equality/clone discussion the owner favored
option 1: implicit capture through an explicitly declared or derived model,
with explicit `snap(x)` available. Model preservation was selected as the useful
general clone guarantee. That later direction was not reconciled into the
snapshot-default documents. The owner has now explicitly raised the mismatch.

This issue records the gap, not a silent change to existing rules or decided
examples. The default-capture question and the observation domain of a particular
contract must be addressed separately. The recently approved StableSnapshot
property is meaningful under either default.

## Required reconciliation

- Consolidate the model-default rule, the explicit Model declaration/derive
  requirements, behavior without a model, and explicit `snap` semantics. Do not
  silently introduce a fallback contrary to the owner's option-1 preference.
- Define field-place capture, receiver/method selection, nested field-wise
  model derivation, and the boundary between capturing runtime values and using
  already-logical snapshots/models. Avoid recursively applying models to every
  logical value or guessing conversions from expected types.
- Inventory RFCs 0001/0002/0005/0006/0008, specification rules, examples and
  lowering gates that need changes; preserve historical logs and identify
  expectation changes under the normal process.
- Separate exact runtime method correspondence over snapshots from laws over
  models. Neither same snapshot nor same model is automatically the relation
  chosen by PartialEq. A comparison may be lifted to models only when model
  equality cannot hide a distinction that the runtime operation makes.
- Specify the policy used by a model-level collection: EqOf<T> currently has
  domain Snap<T>, and cannot silently become a policy on ModelOf<T>. Relate the
  two when the method's relation factors through the chosen model. Keep raw
  projection and model-projection contracts distinct for Borrow too.
- Keep the general clone law as model preservation, with optional stronger
  snapshot preservation. Identify which invariant-bearing derives require
  stronger field equations; model equality does not transport every arbitrary
  representation-dependent proof.
- Preserve explicit snapshot observers for capacity, layout, permissions and
  primitive state transitions. State any model-compatibility laws needed for
  user-facing equality/hash/order observations rather than assuming them from
  the capture default.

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
