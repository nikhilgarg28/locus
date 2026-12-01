# Mechanical validation of Locus proofs and erasure

- **Kind:** design
- **Status:** open
- **Blocks:** I21 checked logical libraries, runtime translation and real Locus acceptance

## Scope

**Owner-agreed direction, 30 November 2026:** choose one narrow end-to-end slice
and build the complete compiler path needed for it, from source syntax through
checking and lowering to executable Rust. Expand language coverage gradually
after that path works. The owner prefers a kernel implemented in Rust, either
written for Locus or obtained from a suitable Lean-compatible Rust crate. The
exact first slice, backend, encoding and implementation schedule are deferred;
this agreement does not start compiler implementation.

I21 collects the standard-library study's mechanical validation obligations.
Rust mirrors test algorithms and particular lowering encodings. They do not
check the authored Locus propositions, derive the right obligations, or show that
the erased program is the one whose behavior those propositions describe.
This issue preserves those distinctions and links the existing specialist work;
it does not authorize compiler implementation or select a new foundation.

The owner has selected Lean's logical foundation and explicit kernel-checked
proofs. A concrete kernel backend/encoding remains unselected, as recorded in
[function extensionality](function-extensionality-kernel.md). It must also realize
the adopted inductive logical data, logical never, sameness and model/snapshot
rules without adding unchecked library laws.

[I26 logical testing](logical-testing.md) separately defines the testing and
counterexample experience. Tests never discharge obligations. Efficient
numeral arithmetic belongs to this issue's kernel implementation choices;
a bigint dependency needs audit and documentation within the existing kernel
boundary, not an automatically new axiom or trust category. A concrete expansion
of trust still needs the required RFC review. No arithmetic dependency or
unchecked native evaluator has been selected.

## Three kinds of evidence

1. **Logical foundation and library proofs.** Encode the selected core; check
   totality/positivity; prove the actual Seq/Maybe and later Map/Set operations
   and laws. See function-extensionality-kernel, logical-never-lowering and
   finite-map-set-representation. A Rust reimplementation is not that evidence.
2. **Runtime-to-logic adequacy.** Generate the right facts from versions, calls,
   loops, loans, drops and unwinding. See [runtime semantics](runtime-semantics.md)
   and [soundness model](soundness-model.md). A kernel can accept a theorem about
   an incorrectly translated program; checking proof terms alone does not close
   this obligation.
3. **Lowering/export fidelity.** Compare the checked and runtime items/bodies,
   native resolution, layout and visibility as RFC 0001 requires. The
   [translation-validation spike](translation-validation-spike.md) is already
   ordered before the semantic slice. Preserve logical type/proof metadata and
   certificate provenance across crates; erasing runtime proof data does not
   erase the checking boundary.

Reconcile the selected rules/examples for each chosen fragment before making
an implementation claim. Existing RFC bodies include older observation and
trait designs; use the recorded reconciliation issues rather than silently
implementing whichever text is most convenient. Production build tasks and
any new trust need their required RFC authorization.

## Candidate workloads; exact first slice deferred

The end-to-end approach is adopted; the workload below remains a candidate.
The initial kernel preference is Rust, not invoking Lean as the production
backend. Decide later between an in-house implementation and an existing
compatible crate after evaluating the required core and its validation. No
specific crate has been selected or evaluated here, and no effort estimate is
established. A separate hand-translated Lean model may help validate definitions
or semantics but cannot substitute for source-to-executable checking. The
selected Lean logical foundation remains unchanged whichever Rust route is used.

The proposed progression is:

- A sealed Small constructor/accessor with branch facts and a genuine proof;
  reject an invalid constructor and inspect the proof's actual assumptions.
- Exact movement and a small mutable-reference/reborrow example, accounting for
  cleanup and final observations under the existing runtime-semantic slice.
- A defined Seq operation and nontrivial library lemma, with explicit proof
  transport rather than an unverified hole or a trusted sequence axiom.
- The I20 separate-crate Small workload: generate the native export, preserve
  invariant metadata, recover the invariant after a native handoff, and reject
  stale-value and callback-certificate claims.
- Then Box and Vec push/pop, once the physical bridge/trust and conditional
  storage prerequisites are available. Do not activate proposed resource trust
  merely to make the example pass.

For each supported example, retain the Locus source, elaborated proposition,
explicit proof/certificate, assumption report and validated erased program.
Replay the stored certificate independently of proof search. Include adjacent
false claims that the real checker rejects; Rust compile errors are not their
substitute. The adopted diagnostic core is part of the first useful milestone.

This workload order is a suggestion, not a newly adopted schedule. The existing staged
pipeline permits an initial locus! block frontend; the .lc study organization
does not require implementing the full file/export driver before any core check.
Keep a prototype's supported subset explicit and reject unsupported logical
reasoning while preserving ordinary Rust behavior.

## I20 carried acceptance obligations

[Sealed Rust interop](sealed-rust-interop-validation.md) is closed at the owner's
request after its runtime/export-shape spike. Its actual Locus acceptance list
remains here: checked constructors/derives, eligible native signatures, invariant
recovery, mutation/version loss, proof-dependent inputs, closure projection and
captures, associated-type exposure, guard contracts, foreign boundaries and
authenticated logical metadata. The ten negative study cases remain uncompiled;
no closure of this issue is justified by the existing Rust test counts.

## Log

### 2026-11-30, I21 follows the locked I20 design

The owner accepted I20's spike and asked to lock the issue and proceed. Recorded
I21 as the next discussion and carried the unfinished mechanical obligations
here. Existing kernel/runtime/translation work remains linked, not replaced.
No implementation start, backend choice, schedule or new trusted entry is
inferred from the request to move to the next issue.

### 2026-11-30, owner selects an end-to-end first slice and prefers a Rust kernel

The owner said:

> we will pick one end to end slide - build the entire compiler pipeline to unblock that - from syntax all the way to checking and lowering and then gradually expand the language.

For the kernel:

> I'd actually prefer to write own kernel in Rust - it's almost certainly not a lot of work (or use an existing Lean compatible rust crate). Either way, we can figure all this out a bit later

Record the complete-pipeline/narrow-language strategy and Rust kernel preference.
The concrete slice and backend remain deferred, as does an implementation start.
The owner's expectation about effort is not a measured result; the required
checking rules, conversion, inductive support and validation must be scoped when
that backend is selected. No new logic, trust entry or implementation is added.

### 2026-11-30, I26 separated from pipeline and arithmetic implementation

The owner settled logical testing as a separate tool policy. Concrete proofs
and lemmas retain kernel-only acceptance; test evaluation and replay cannot
discharge obligations. Efficient numeral arithmetic is part of the existing
kernel implementation boundary, and any bigint dependency must be audited and
documented there. This neither chooses the backend/dependency nor adopts a new
axiom. I26's test observers, unsupported-evaluation reporting and independent
native contract testing remain its own implementation work.
