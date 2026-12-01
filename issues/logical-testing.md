# Logical testing, counterexamples and native contract observers

- **Kind:** design
- **Status:** open
- **Blocks:** I26 test tooling and runtime checks of designated/assumed contracts
- **Rules:** `proofs.procedures.compute`, `proofs.procedures.expand`

## Adopted policy; implementation remains open

The owner settled I26 on 30 November 2026. The canonical policy is
[RFC 0003's logical-testing section](../design/rfcs/0003-proof-construction.md#logical-testing-and-counterexamples-i26).
The original discussion's final fresh topic is settled; this issue tracks
delivery rather than reopening the proof/test distinction.

- Concrete computation proofs and universal lemmas are checked by the kernel.
- Evaluation, property tests and counterexample search never discharge an
  obligation; diagnostic success is not a certificate.
- Prioritize counterexample search and runtime contract tests that inspect
  native storage independently of the ghost state/assertion under test.
- Distinguish concrete execution failures, obligation counterexamples with
  unestablished reachability, and inconclusive searches. Raw solver assignments
  remain unvalidated candidates until checked against the actual definitions.
- Bounded replay upgrades the label only when it reproduces the violation.
  Failure within bounds proves neither validity nor unreachability.
- Test-only observations cannot authenticate snapshots, proofs or permissions.
  Production erasure, privacy, scope and proof acceptance remain unchanged.
- Supported finite evaluation requires enumeration/decision procedures; report
  unsupported constructs and limits explicitly. Do not replace logical equality
  or a collection policy with runtime equality.
- Efficient kernel arithmetic and dependency choices remain with
  [I21](mechanical-locus-validation.md), within its existing trust boundary.

## Implementation work

1. A shared evaluator for the explicitly supported computable logical fragment,
   operating on actual elaborated definitions. Define decision-procedure and
   finite-enumeration interfaces without a back door to proof acceptance.
2. Concrete proof-example and universal-lemma test organization, preserving
   deterministic checking and independently replayable proof artifacts.
3. Counterexample generators, input shrinking, report schema and budgets,
   integrated with [proof diagnostics](proof-debugging.md). Preserve validity
   premises, contexts, source/contract versions and reproduction information.
4. Replay of actual runtime behavior. Define how to obtain an isolated test
   harness when a source obligation fails, without treating it as a checked
   build, exporting unfinished proofs or creating authenticated ghost data.
   A related state is not enough: replay must witness the claimed violation.
5. Native contract observers and shadow instrumentation, with explicit coverage
   limits for erased data, abstract external observations, barriers and callable
   logical values. Observe native storage independently of a maintained model.
6. Cargo test integration and optional reuse of Rust generators. Exact commands,
   attributes, logical generators, dependencies and artifact schemas are not
   selected yet. Unavailable evaluation is never reported as a passing test.

## Acceptance workload

The six agreed targets are a concrete Seq computation proof, a reachable loop
failure, a deliberately wrong Vec::pop contract, unsupported noncomputable
evaluation, an unreachable state admitted by a weak invariant, and a broken
wrapper that updates only its ghost model. Keep the latter contract/bridge
mutations in test fixtures, not the production trusted registry.

A useful weak-invariant fixture starts at i = 0 and increments by 2 while
i < 10, with invariant 0 <= i <= 10. The abstract state i = 9 admits a step to
11, although the actual execution visits only 0, 2, 4, 6, 8 and 10. Report the
failed preservation obligation without asserting a runtime failure. General
bounded replay's failure to find a state is not a proof of unreachability.

Test both successful label promotion and exhausted replay without promotion.
These are future tool workloads, not executed tests or decided new syntax.
Keep I21's source-to-proof-to-Rust adequacy checks distinct from their diagnostic
results. Passing Rust mirrors does not validate the logical definitions.

## Log

### 2026-11-30, owner settles I26 tooling policy and bounded replay

The owner agreed to concrete example proofs, universal lemmas and separate
evaluation/property testing, then accepted the reviewed distinction between
kernel acceptance and test output. The settled review prioritizes counterexample
search and independent native contract observations, retains explicit refusal
of unsupported evaluation and production erasure, and leaves kernel arithmetic
with I21. It adds bounded replay: upgrade an obligation counterexample only when
an actual run reproduces the violation; otherwise retain its label and limits.
Recorded the six acceptance cases and concrete interface/implementation gates.
No new axiom, trusted dependency, compiler implementation or test runner is added.
