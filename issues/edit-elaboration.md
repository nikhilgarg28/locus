# Elaborating and validating scoped edit regions

- **Kind:** decision
- **Status:** open
- **Blocks:** full edit! specification, faithful checking/export lowering and boundary cases
- **Rules:** `contracts.invariants`, `contracts.invariants.reads`, `contracts.invariants.proof-holders`, `contracts.invariants.acquisition`, `contracts.invariants.observed`, `contracts.final.pending`

## Settled scope and unresolved questions

The owner adopted [scoped edit!](../design/scoped-editing.md), including its
uniform abort-on-escaping-unwind policy for structs/tuples with or without
proofs. This issue does not ask to choose that architecture again. It retains
source choices not settled by the owner, and their validation requirements.

1. Direct named proof fields have closing named meta obligations. Choose the
   source binding for tuple proof components, affected enclosing owners and
   multiple same-named proof fields. Never drop an enclosing obligation because
   its label is inconvenient; whether a case is unsupported initially or gets a
   qualified closing label must be explicit.
2. Choose closing evidence for proof-holding fields such as Option<@P>.
   Their runtime tags cannot be erased or fabricated by a logical meta result.
   A record with such a field must not gain a stale proof by keeping Some's tag
   and silently reinterpreting its payload after a dependency changes. The
   adopted general scope does not supply this missing elaboration automatically.
3. Choose whether/how extra meta results escape a region, separately from the
   generated preservation entries. Unconditional ordinary results must not
   become conditional runtime values. Existing native-validity rules apply.
4. Specify capture of outer locals and cleanup ordering for the generated body;
   no general closure contract feature is implied. Define target recognition,
   evaluation once, compound places, privacy and binding to the designated
   construct without intercepting unrelated Rust macros called edit.

## Validation and reconciliation work

- Reconcile RFC 0002's adopted decision and the vision with contracts/runtime
  rules and litmus. Preserve old rejection cases outside edit!, and identify
  any text/outcome changes explicitly. Add rule IDs with positive and negative
  boundary examples before claiming normative migration complete.
- Type-check the field view without producing an ordinary whole owner or
  exposing its suspended proof fields. Track all enclosing dependencies,
  aliases, old/future snapshots, type-derived facts and field-loan descendants.
- Prove final-state preservation through branches and local cleanup, while
  preserving field initialization and each component's own invariants. No
  pending final value may be stored as ordinary data.
- Exercise a real in-place arena push/root update; a proof-free struct and
  tuple; private fields; Pin projection rejection; failed restoration; whole
  owner use; escaping field references; early exits; await; and nested owners.
- Test panic before any edit, after a write, in local cleanup and after a
  completed region. The first three abort even without proofs; the last unwinds
  normally. Include a panic caught within the region without restoring access
  prematurely. The protection must beat invalid-owner cleanup in every case.
- Compare checking/runtime/export resolutions and behavior. Keep native resource
  obligations independent of conditional evidence. Measure actual guard code
  rather than transferring cost measurements from a different call probe.
- Dismantling and terminal Drop remain separate protocols; neither is justified
  by compiling an edit! view. Resource authenticity remains independent too.

These are unimplemented requirements. Neither Rust compiler acceptance nor a
hand-authored control-flow model establishes a checked Locus derivation.

## Log

### 2026-11-29, edit! adoption and publication request

The owner said:

> Great - let's consider it adopted, push it in PR in background and open the next issue

The architecture decision closes in invariant-repair-regions. This issue retains
unsettled boundary source rules, the coordinated migration and lowering tests;
they are not silently filled in by a convenient implementation choice.
