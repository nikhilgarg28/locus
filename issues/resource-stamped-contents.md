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

The next owner discussion after this correspondence task is
[temporary incompleteness and repair regions](invariant-repair-regions.md).
That candidate could simplify maintaining owner invariants; it does not supply
token authentication or physical authority.

## Current fragment proposal, not yet adopted

Claude's follow-up proposes an unconditional runtime content capability alongside
shape authority, with knowledge of its typed contents conditional on observation
evidence. Tokens do not enter meta results, and refinements do not add ordinary
result components. A bound-free Perm carrier needs its conditional Resource
interpretation defined; moving bounds alone does not establish that semantics.

For typed contents S, investigate an exclusive whole-allocation algebra:
Empty, Auth(S), Frag(S), Both(S,S), Conflict. Empty is the unit for every element;
Conflict is absorbing. Auth(a) joined with Frag(b), in either order, is Both(a,b).
Two Auth pieces, two Frag pieces, or Both joined with a nonempty piece conflict.
Auth/Frag alone are valid; Both(a,b) is valid exactly when a === b; Empty is valid
and Conflict invalid. Prove every Resource law on all descriptions, including
invalid Both, rather than treating the table as a trusted axiom.

A client cannot change a fragment's contents by frame-preserving update: the
matching authoritative frame prevents it. Abandonment and trivial splits with
Empty are possible. Duplication is not. A bridge owning the protected authority
and borrowing/owning the complete client fragment may update the pair together,
provided its physical correspondence obligation holds. Later per-slot splitting
requires its own algebra and loan-composition argument.

The shape/content instances may differ. Their certified bindings to one
allocation use identities only and belong in the base contract for every T.
Reading those identities must not require observing the typed payload.

Conditional proof-field initialization and preservation remain a proposed
extension: every transition capable of changing dependencies must preserve the
invariant whenever its condition holds, even through a weaker interface. Private
fields constrain direct access, but exported mutable references, delegated
helpers, generated code and Drop must also be covered by the preservation or
loan protocol. The obligation cannot depend only on a function's module.

Straight-line push/pop/get_mut are acceptance targets, not established successes
under today's first milestone. A loop preserving validity by calling a certified
operation need not inherently require new annotations; whole-traversal content
contracts may need refinement-only loop invariants. Generic extend is an
additional target for [the conditional-annotation milestone](conditional-refinement-annotations.md),
alongside the existing non-contiguous hashing traversal.

Required negatives include fresh-instance forgery, altering contents at an
existing instance, duplicating writable fragments, and stale conditional state
after a base-interface mutation. Positives should exercise generic push/pop and
unconditional destruction for a closure element. These are proposed tests; no
new outcome or completed proof is claimed here.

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

### 2026-11-29, Claude follow-up and queued repair-region discussion

The owner shared Claude's reply accepting unconditional runtime capabilities and
proposing a concrete exclusive authority/fragment algebra, conditional field
preservation and identity-only allocation bindings. The record above includes
the unit exception, all-description proof obligations, boundary-preservation
qualification and the distinction between loop validity and traversal contracts.
This is review input, not owner adoption of those proposed rules. The owner
separately requested the repair-region idea be queued as the next issue.
