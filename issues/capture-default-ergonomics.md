# Capture default, explicit models and ergonomics

- **Kind:** decision
- **Status:** open
- **Blocks:** final capture spelling and reconciliation of model-grounded contracts
- **Rules:** `models.observation`, `models.capture.fields`, `models.capture.methods`, `traits.equivalence`

## Question

Choose between model-default capture with explicit `snap`, and snapshot-default
capture with the owner's preferred postfix `#` for a model. Hold the recent
model-grounded comparison/clone/hash contract direction constant. This question
reopens the default deliberately; it does not change the settled reason for
model-preserving clone or make ordinary Rust traits require Model.

## Evidence and options

The [fourteen paired workloads](../studies/capture-ergonomics/REPORT.md) favor
model-default for client contracts and snapshot-default for representation
work. The author leans model-default for the public default, with explicit
snapshots in low-level code. Neither candidate is mechanically verified.

The ten Rust encoding probes and twenty lexer probes establish narrower facts:
compact `x#` cannot enter the current function-like macro in editions 2021/2024;
`x #` can. Stored `Snap<T>` cannot generally infer T for a later model conversion.
An associated-type supertrait bound can avoid repeating the model's comparison
bound in the tested encoding.

## Decisions still needed

1. Choose the capture default; no fallback Model is proposed.
2. If snapshot-default is selected, specify `#`'s accepted operands, precedence,
   field-place behavior, stored-snapshot behavior and macro-stage spelling.
   Keep `T::model(s)` for an explicit origin. A source parser can support compact
   `x#` later; changing the first-stage pipeline is a separate cost.
3. Specify whether post-capture field lookup always requires a whole available
   parent observation. Both candidates in this study use the owner's stated
   post-capture rule, with `snap(p.field)` as the explicit partial-place route.
4. Decide how the source exposes implied model relation bounds. The study's
   associated-type supertrait form is a tested candidate, not a new spec rule.

Public representation-equality warnings and observation-type diagnostics are
recommended ergonomics, not semantic requirements or substitutes for deciding
these rules. Missing a marker in a negation, implication premise or a normalized
field projection can change a claim without producing a type error.

## Log

### 2026-11-28, owner requests a comparative ergonomics spike

The owner asked:

> why don't you do a spike and try to develop POV on ergonomics?

Recorded the comparison and unresolved syntax/typing questions without adopting
either default or changing decided examples. The paired workload, source report
and executable probes are review inputs. Reconciliation remains tracked by
[model-capture-and-trait-observations](model-capture-and-trait-observations.md).
