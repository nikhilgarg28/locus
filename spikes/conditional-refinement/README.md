# Conditional refinement spike

Experiment requested on 2026-11-28, based on PR26 at `2aaf762`. This tests
separate native and refined typing bodies, conditional evidence at method and
implementation level, call-target preservation, and a small model of the two
proof contexts. It adopts no semantics or trusted facts. Nothing outside this
spike depends on its implementation.

## Result

**The two-interface lowering has a viable Rust shape, and the explicit proof
model supports the proposed separation of obligations.** This does not close
the compiler or kernel gates. There is no Locus compiler in this experiment.

On `rustc 1.100.0 (0ef1bc386 2026-11-09)` and Z3 4.15.4:

- 13 runtime tests pass in debug and optimized test builds (26 executions).
- Three separate downstream programs compile and run: native use, a never-called
  refined typing caller, and an intentionally forged public marker.
- Seven negative Rust probes fail with the expected error codes.
- Five textual MIR comparisons find four matches and reject one intentional
  runtime call-target divergence.
- 28 explicit SMT queries match their expected SAT/UNSAT outcomes; a small
  policy harness produces the expected verdicts for 14 modeled programs.

Machine-readable evidence: [summary](results/summary.json),
[commands](results/runs.json), [runtime output](results/tests-debug.log),
[call targets](results/call-targets.json), [queries and countermodels](results/proof-contexts.json),
and [modeled verdicts](results/program-verdicts.json).

The queries are hand-written verification conditions, not output from a Locus
parser or translator. The program harness checks those obligations; its
rejections are not compiler diagnostics. Rust checking stubs and marker traits
are deliberately not proof certificates. No Locus kernel, source checker,
automatic contract-view selector, or evidence registry ran.

## What was built

| Part | What it tests |
|---|---|
| [rust/lib.rs](rust/lib.rs) | Weak native implementations plus separate stronger checking functions; method-level Relay and Hash, implementation-level Wrapper PartialEq, builder associated-type evidence |
| [rust/tests.rs](rust/tests.rs) | Native execution with ordinary and modeled hashers, defaults, builders, failure and invariant counterexamples |
| [rust/dispatch.rs](rust/dispatch.rs) | Different method resolution under different bounds, and a pinned native target |
| [cases](cases) | Separate downstream compilation and expected rustc failures |
| [proof_contexts.py](proof_contexts.py) | Explicit native/refined assumptions, runtime obligations, meta results, ancestor obligations, loop and failure queries |
| [Future Locus crate](../../studies/conditional-refinement/README.md) | Annotated candidate source, independent of the Rust experiment |

The runtime and stronger checking bodies share small Rust body macros. Calls
are pinned with native UFCS. Proof-shaped results are non-running typing stubs,
and their bodies panic if executed. The stronger caller binds them only in a
function whose type is checked but which is never called. The toy support rlib
contains both sets of items; a real compiler must keep checking artifacts and
certificate registration out of the public runtime interface.

## Compiler findings

### Separate checking functions avoid E0276

A literal `Reader` implementation whose method changes `S: Source` to
`S: SmallSourceEvidence` fails with E0276. A native implementation under the
original bounds plus a separate checking function under stronger bounds
compiles. The same shape works for Hash with unrestricted native `H: Hasher`.

An ordinary downstream Rust client calls Relay with a source returning 500 and
hashes Key with DefaultHasher, which has no marker in this experiment. Neither
call needs stronger evidence. The stronger typing interfaces reject those same
arguments when their evidence is absent (E0277).

### Method and implementation conditions can coexist

`Wrapper<T>` has one native PartialEq implementation under `T: PartialEq`.
The checking interface additionally requires `T: EqEvidence`. Native equality
works for NativeEqOnly, while requesting its stronger checking interface fails.
No blanket foreign implementation or second runtime implementation is needed.

This tests the Rust shapes, not the truth of an equality bridge or a generic
erasure/export theorem. Coherence and exact native implementation identity
remain obligations of real certificate registration.

### Associated-type evidence needs elaboration

The declaration `BuilderEvidence: BuildHasher where Self::Hasher:
HasherEvidence` does not make every use of `B: BuilderEvidence` type-check by
itself on this toolchain. A checking function without the repeated
`B::Hasher: HasherEvidence` clause fails with E0277. Materializing that bound
in the generated function fixes it.

This need not become a source-level annotation burden. It is a concrete
requirement for skeleton elaboration and its diagnostics.

### Two successful compilations can choose different methods

In the adversarial probe, `x.go()` under `T: BorrowGo` calls the shared-reference
method and returns 11. Adding `ValueGo` selects a by-value method and returns 22.
Pinning `<T as BorrowGo>::go(&x)` makes both return 11. The MIR comparison detects
the mismatch. Relay, Key and Wrapper have matching native call lists.

Adding ValueGo would itself violate the proposed rule against adding runtime
capabilities; this is an adversarial lowering test, not an accepted refinement.
It demonstrates why blindly recompiling source under different bounds is not a
correspondence argument. The real driver must preserve resolved call identities,
substitutions and adjustments, not just compare these textual method names.
This spike reads toolchain-specific textual MIR and does not implement the
general compiler driver check.

### Public evidence markers are forgeable

An ordinary Rust downstream crate implements SmallSourceEvidence for a source
that always returns 500. Rust accepts it. The explicit certificate query rejects
the claimed `n < 4` contract. A private Proof constructor prevents direct
construction (E0423), but does not repair the public marker problem.

Real evidence must come from checked implementation-bound metadata. Neither a
public marker nor an uncallable-looking Rust function is that mechanism. This
reproduces an existing evidence-registration gate rather than proposing new trust.

## The two proof contexts

The native context retains native value validity and unconditional helper
contracts. Conditional call facts enter only the refined context. Runtime
obligations are discharged in the native context; stronger success cannot
rescue a failure there. The refined context follows the body and proves the
additional result. This avoids classifying the provenance of each individual
proof for the simple cases, but still needs a real source-to-VC translation.

| Modeled case | Result |
|---|---|
| Relay result | Refined context proves `n < 4`; native context has a countermodel |
| Key state transition | Two write contracts compose to the specified two-step effect |
| Wrong event order | Countermodel for uninterpreted step; a commutative sample hasher alone would miss it |
| Sealed construction, proof precondition, unchecked index | Native obligation fails despite a successful stronger proof |
| Unreachable branch from conditional contradiction | Native path remains feasible; cannot justify runtime elimination |
| Runtime guard before sealed construction | Native context independently proves the required fact |
| Unconditional verified helper | Its guarantee remains usable in the native context |
| Ancestor result guaranteed only under child assumptions | Ancestor check fails; strongest-contract proof alone is insufficient |

The sealed runtime counterexample contains only a PhantomData stand-in. Rust
compiles it and an ordinary source returns 500. It shows why erased Rust
type-checking alone cannot establish Locus invariants; it is not a claimed
Locus acceptance or an executed unsafe memory access.

## Hashing results

Key's ordinary native body matches two different sample interpreters across
36 key/initial-state combinations for each interpreter. Tagged distinguishes
the U32 and U8 operations. ByteSum uses Rust's default write_u32, so its correct
model sums the native-endian bytes: writing 256 changes its state by 1, not 256.
The model of an inherited method must match that actual default.

The event-order test deliberately passes under ByteSum but fails under Tagged.
The abstract query rejects reversed order without choosing either hasher.
This supports generic state correspondence, not an exact-emission theorem.

The digest queries require both trace equality and equal starting state. Removing
either premise admits a countermodel. A concrete Seeded builder supplies equal
initial states for repeated builds, and its native default hash_one matches the
specified fold in the sample. Different builders can yield different digests.

String and str produce equal observed native traces for the sample recorder.
This is not a universal StdText adapter proof, nor a certificate for private
standard helpers or arbitrary user hasher overrides. The prototype models only
three event forms, not the full native Hasher inventory.

## Loops

The result-only model cannot prove a loop's final state: at the join it has no
relationship between the current hasher and processed prefix. The policy harness
reports a missing refinement-only invariant.

For the proposed future rule, three local queries establish initialization,
preservation and exit of `state === run(entry, traces(prefix))`. Preservation
assumes an explicit instance of the ordinary run/concat lemma; this spike does
not prove the sequence library or an arbitrary loop. A separate counterexample
confirms that this stronger invariant still cannot discharge a native runtime
precondition. This supports investigating view-specific proof annotations; it
does not adopt a syntax or automatic classification rule.

## Unwinding and Claude's correction

The current `contracts.invariants.observed` rule already prohibits observing a
broken proof-bearing value, including from a catcher or destructor.
`contracts.invariants.acquisition-unwind` provides the decided abort boundary;
whole-value replacement is the other applicable route. This review found no new
gap in those rules. The earlier concern should not be presented as a missing
general invariant-validity principle.

Rust tests show both sides: a deliberately bad plain-Rust object exposes an
invalid boolean stand-in after a partial write and panic; an object updated by
valid whole-value replacement preserves its numerical invariant on unwind.
These observations neither implement Locus's proof fields nor prove its rules.

What remains open is a verified catch_unwind interface, exceptional-state/alias
translation, and an explicit unwind-correspondence clause for trusted native
hasher adapters. The SMT model supplies no successful transition on failure.
Given a valid fresh capture, later successful transitions can be reasoned about
from that unknown state. No hashing-specific recovery ban or abort policy is
required by the state-simulation architecture. This spike does not claim that
verified catch_unwind source is currently supported.

## Recommendation and remaining work

The results support continuing with ordinary state-based Hash/Hasher refinements
and one conditional-evidence rule at method and implementation level. A first
implementation can confine use of additional evidence to result proofs while
checking native obligations independently. View-specific loop annotations are
a plausible subsequent extension.

Still required before claiming sound implementation:

1. Real parsing, elaboration, proof-context construction and kernel checking.
2. Native validity for every exposed view, including sealed values, resource
   obligations, retained effects and all control-flow exits.
3. Resolution based on compiler identities and receiver/type adjustments,
   preserving the selected native body across checking views.
4. Checked, cross-crate evidence registration and full associated-bound handling.
5. Full native Hasher defaults/overrides, builders and standard adapter contracts.
6. A general verified catch interface and exceptional-state treatment.

The decision remains [open](../../issues/conditional-refinement-validity.md).
No normative rule, decided litmus outcome, RFC status or trust entry changed.

## Reproduce

Install the version in requirements.txt into your Python environment, then run:

```sh
python3 spikes/conditional-refinement/run.py --rustc /path/to/rustc
python3 studies/check_layout.py
```

The runner downloads nothing. This workspace used the existing solver with
`PYTHONPATH=/tmp/locus-borrow-z3`. Binaries and MIR stay under ignored target/;
commands, diagnostics, formulas and countermodels are recorded under results/.
Optimized runs optimize the test crate; the support rlib is built once without
`-O`. A timeout, unknown solver result, unexpected diagnostic or mismatch fails
the runner. The study layout check checks paths only, not Locus compilation.
