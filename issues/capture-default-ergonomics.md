# Capture default, explicit models and ergonomics

- **Kind:** design
- **Status:** open
- **Blocks:** migration of the owner-selected capture design into specification, lowering and examples
- **Rules:** `models.observation`, `models.capture.fields`, `models.capture.methods`, `traits.equivalence`

## Decision settled; migration remains open

The owner selected **model-default capture without fallback** after the paired
workload, then approved explicit `snap!`/`model!`, inert structural field paths,
closed compiler snapshot representations, bounded integer snapshots, independent
model-side derives and the standard-trait observation inventory. The canonical
[approved record](../design/model-capture.md) and RFC 0002 decision 129 record the
choice. This issue is now design/reconciliation work, not a request to choose the
default again. It remains open because no accepted RFC/specification migration
or compiler implementation has completed it.

The 30 November follow-up additionally adopts automatic structural models for
eligible Locus-defined types, conditional on the necessary field evidence.
Explicit Model derives or implementations take precedence. This reduces the
need to request structural derives; it does not add snapshot fallback, automatic
logical relation derives, or Model bounds on runtime collection declarations.

## What must be implemented and reconciled

- Keep `#` for meta results; the postfix model operator was the alternative
  studied, not the selected design.
- Elaborate snapshot/model selection before observations, including `final!`,
  without evaluating arbitrary runtime code or reborrowing suspended sources.
- Permit roots with supported structural field/tuple and built-in reference
  projections in explicit `snap!` and `model!`. Unqualified field access remains
  after model capture, so old sibling examples need explicit source changes.
- Protect compiler-generated snapshot identities against user implementations,
  including aliases, without closing ordinary logical types that snapshot to
  themselves. The fixed `==` on NatN/IntN means sameness; it is not a user hook.
- Generate `Model` and `#[model(derive(...))]` independently of native trait
  derives. Preserve native-only uses and conditionally expose certificates.
- Validate cuts, recursive/generic types, proof-dependent fields, associated
  evidence bounds and source-type retention for saved observations.
- Complete the expectation inventory in
  [model-capture-and-trait-observations](model-capture-and-trait-observations.md).

## Evidence limits

The [fourteen paired workloads](../studies/capture-ergonomics/REPORT.md) favored
model-default for client contracts and snapshot-default for representation
work. Their integer snapshots were Nat/Int and they used the then-candidate
syntax: the study did not test the final bounded, closed snapshot API. The Rust
probes establish only specific lexer/encoding facts. No Locus proof was checked.

## Log

### 2026-11-28, owner requests a comparative ergonomics spike

The owner asked:

> why don't you do a spike and try to develop POV on ergonomics?

Recorded the comparison and unresolved syntax/typing questions without adopting
either default or changing decided examples. The paired workload, source report
and executable probes are review inputs. Reconciliation remains tracked by
[model-capture-and-trait-observations](model-capture-and-trait-observations.md).

### 2026-11-28, owner adopts the capture design and requests PR update

The owner said:

> Sure, let's go with model based capture.

After the review and the separate model-derive attribute proposal, the owner
said:

> Agree with everything.

For bounded integer snapshot equality, the owner added:

> If possible, we should also throw in == which under the hood will be identical to ===

and requested a background commit and PR update. Recorded the complete decision
in [model-capture](../design/model-capture.md), including the limited NatN/IntN
exception, without rewriting decided outcomes piecemeal. Changed this issue from
a decision question to design work; its previous log remains intact. I23/I24 in
the [discussion ledger](https://chatgpt.com/space/page_23235d6240b881919c6d8a182c29fd09)
are settled by this record; I09 permissions is the next substantive discussion.

### 2026-11-30, automatic structural models adopted

The owner accepted automatic structural generation and selected explicit
derive/impl precedence instead of a separate opt-out marker. Updated the
[canonical record](../design/model-capture.md) and the reconciliation inventory.
The earlier capture study remains historical and does not test this addition.
I19's library-contract direction is recorded separately; I20 is next.
