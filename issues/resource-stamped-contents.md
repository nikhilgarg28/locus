# Explicit typed content after the stamped-lookup counterexample

- **Kind:** design
- **Status:** open
- **Blocks:** verified conditional content observations over unbounded native storage
- **Rules:** `contracts.final.pending`, `logic.types.positive`

## Chosen direction

The owner approved explicit frozen typed content, with unconditional base shape
and authority, on 2026-11-29. [RFC 0009](../design/rfcs/0009-permissions-and-resources.md)
records that architecture. No global historical accessor or first-order stopgap
is adopted, and per-write version stamps are absent from the minimal base.
The file keeps its permanent name and earlier logs as the history of the rejected
stamped proposal. The [typed-content spike](../spikes/typed-content/REPORT.md)
contains the replacement workload, not a production implementation.

## Why the global accessor was rejected

For a stable payload with a logical function f, define d(v) to be zero on None
and stored<Payload>(v).f(v)+1 on Some. Writing Payload{f:d} with the proposed
recording certificate gives d(k)=d(k)+1 at the returned version. Freshness,
Maybe lookup, StableSnapshot and final-value restrictions do not block it.
No loan is involved. The annotated [counterexample](../spikes/destructor-cleanup/locus/content-cases/higher_order_diagonal.lc)
is not compiler-checked, but its proposed logical equations are contradictory.
A universal opaque world argument does not itself remove the feedback.

## Remaining design/implementation obligations

- Normalize conditional storage to explicit typed contents only under appropriate
  observation evidence, without imposing that bound on the runtime container or
  its Drop implementation. Distinguish Snapshot type availability from the
  StableSnapshot premise for persistent current-content correspondence.
- Derive or store a conditional correspondence invariant: matching shape and
  allocation identity alone do not certify arbitrary typed contents as current.
  Protect construction/mutation in the defining module too; an ordinary private
  record is not authentic. The spike's `forge_current_content.open.lc` exposes
  this still-missing gate in its illustrative layout.
- Expand aliases, associated types and deferred capture families before logical
  strict-positivity checks. Rust variance/marker acceptance is insufficient.
- Preserve binding identity and base resource obligations without requiring whole
  snapshots of unobservable T; partial final-field capture is a concrete test.
- Restore typed content at original-loan completion through reborrows, unwind,
  replacements and forgotten references. Do not use a runtime guard or store
  unresolved final terms as data.
- Implement generic refinement-only internal annotations needed by methods that
  maintain content fields, plus a total public observer/Model validity policy.
- Mechanize the joint resource/physical/observation contracts and check the Locus
  workloads. The Rust/Python experiments do not provide those proofs.

## Acceptance workload

An unbounded owner destroys a closure or foreign value using only base facts.
The same native operations gain content certificates for supported observable T.
A logical function captures an earlier frozen sequence and remains usable after
the live owner changes. A same-family chain of earlier frozen functions is also
allowed. Negative self-content argument types, including hidden aliases/carriers,
are rejected for the logical capability. Frozen data grants no physical authority.
Pending typed content remains proof-only until its loan completes.

## Log

### 2026-11-29, PR 31 shape/content extension

After review of the proposed stamps, the owner said:

> Go for it

The follow-up uses Maybe-valued historical observations, leaves future stamps
inside final-value proofs, and retains protected physical authority. Rust/Miri
and finite diagnostic results are in the spike; no Locus source was compiled.
The experiment also identified the distinction between an unknown historical
binding and a logical None equation. This issue records the remaining semantic
and implementation obligations rather than declaring the representation settled.

### 2026-11-29, higher-order diagonal during the same extension

The first-order model passed, but extending its payload to a logical function
exposed the diagonal above. The corresponding Rust/Python recursion failure is
only a diagnostic; the logical equation is the soundness argument. The generic
content candidate is now explicitly marked refuted. Base shape/destruction and
the native one-word owner results remain valid within their reported scope.

### 2026-11-29, explicit typed content adopted

The owner approved the minimal base/explicit typed-content direction and asked
to proceed. The new experiment exercises conditional carrier normalization and
functions over earlier frozen values. RFC 0009 and the review checklist record
the joint consistency requirement. Positivity/conditional invariant elaboration
and physical correspondence remain open; the former global API is not revived.
