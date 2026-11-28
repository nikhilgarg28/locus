# Conditional refinement spike

Experiment requested on 2026-11-28, based on PR26 at `2aaf762`. This tests
separate native and refined typing bodies, conditional evidence at method and
implementation level, call-target preservation, and a small model of the two
proof contexts. It adopts no semantics or trusted facts. Nothing outside this
spike depends on its implementation.

**Subsequent owner decision, 28 November 2026:** the
[canonical design](../../design/meta-results-and-refinement.md#conditional-evidence-and-native-validity)
now records option 1 as the first milestone, including hand-written conditional
implementations. Named conditional bindings and internal annotations have a
required [open design follow-up](../../issues/conditional-refinement-annotations.md).
This decision does not increase the experiment's verification coverage.

## Result

**The Rust probes support the separate-skeleton encoding. The useful logical
counterexample is that reversed writes fail for an uninterpreted step even
though a concrete commutative hasher hides the error.** The remaining SMT
examples illustrate proposed obligations; they do not validate a verifier or
its isolation of proof contexts. There is no Locus compiler in this experiment.

On `rustc 1.100.0 (0ef1bc386 2026-11-09)` and Z3 4.15.4:

- 13 runtime tests pass in debug and optimized test builds (26 executions).
- Four separate downstream programs compile and run: native use, a never-called
  refined typing caller, an intentionally forged public marker, and associated
  supertrait evidence propagated through downstream generic callers.
- Seven negative Rust probes fail with the expected error codes.
- Seven textual MIR comparisons find five matches and flag two intentional
  call-target divergences, including a logical stub lowered with a receiver.

For reproducibility, the auxiliary files also retain 29 hand-written SMT
queries and 14 policy examples. Several queries simply reuse a premise as the
goal. The policy harness encodes which context receives each obligation; its
verdict count is not evidence that context separation has been implemented or
tested. These counts are inventory, not verification coverage.

Machine-readable evidence: [summary](results/summary.json),
[commands](results/runs.json), [runtime output](results/tests-debug.log),
[call targets](results/call-targets.json), [queries and countermodels](results/proof-contexts.json),
and [modeled verdicts](results/program-verdicts.json).

The queries are hand-written formulas, not output from a Locus parser or
translator. The policy harness illustrates the selected routing of obligations;
its rejections are not compiler diagnostics. Rust checking stubs and marker traits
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

The runtime and stronger checking bodies share small Rust body macros with
unqualified method calls. Rust resolves each, and the comparison records whether
the targets agree. The dispatch probe separately includes a hand-qualified
positive control; it is not an automatically pinned lowering. Proof-shaped results are non-running typing stubs,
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

### Associated-type evidence has a directly elaborated supertrait form

The old spelling `BuilderEvidence: BuildHasher where Self::Hasher:
HasherEvidence` fails at generic use sites without a repeated clause (E0277).
The simpler spelling `BuilderEvidence: BuildHasher<Hasher: HasherEvidence>`
propagates that bound automatically. The support trait now uses this form;
the downstream probe calls through two generic functions without repeating
the associated-type requirement. The negative probe retains the old spelling
locally to show the difference.

This closes the extra-annotation concern for this tested shape. It does not
establish all associated-type, higher-ranked or recursive bound elaboration.

### Two successful compilations can choose different methods

In the adversarial probe, `x.go()` under `T: BorrowGo` calls the shared-reference
method and returns 11. Adding `ValueGo` selects a by-value method and returns 22.
Hand-qualifying `<T as BorrowGo>::go(&x)` makes both return 11. The MIR comparison
detects the mismatch. Relay, Key and Wrapper have matching native call lists
even with unqualified source calls.

Adding ValueGo would itself violate the proposed rule against adding runtime
capabilities; this is an adversarial lowering test, not an accepted refinement.
It demonstrates why blindly recompiling source under different bounds is not a
correspondence argument. The real driver must preserve resolved call identities,
substitutions and adjustments, not just compare these textual method names.
An additional probe models a logical supertrait whose checking stub was
incorrectly given a receiver: it returns 33 instead of 11. Lowering that stub
as an associated function with an ordinary argument makes runtime method
syntax ignore it and restores 11. Logical stubs should not be method candidates;
name hygiene and the logical/runtime boundary remain necessary too.

The initial recommendation is **compare and reject**: emit both skeletons,
record resolved calls after rustc type checking, and reject a mismatch with a
request to qualify the source call. Textual lowering cannot automatically
insert resolved paths before resolution. A staged resolve-and-rewrite compiler
is a separate option, not something this spike implements. This spike reads
toolchain-specific textual MIR, not production compiler DefIds and adjustments.

### Public evidence markers are forgeable

An ordinary Rust downstream crate implements SmallSourceEvidence for a source
that always returns 500. Rust accepts it. The explicit certificate query rejects
the claimed `n < 4` contract. A private Proof constructor prevents direct
construction (E0423), but does not repair the public marker problem.

Real evidence must come from checked implementation-bound metadata. Neither a
public marker nor an uncallable-looking Rust function is that mechanism. This
reproduces an existing evidence-registration gate rather than proposing new trust.

## The two proof contexts

The proposed native context retains native value validity and unconditional helper
contracts. Conditional call facts enter only the refined context. Runtime
obligations are discharged in the native context; stronger success cannot
rescue a failure there. The refined context follows the body and proves the
additional result. This is a proposed checking discipline, not a result
established by the harness. The harness is explicitly configured to route
obligations this way and cannot detect a compiler that routes them incorrectly.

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

The candidate Locus rejection sources now use refined method implementations
with actual weaker native views. The original free functions retained their
SmallSource bounds and did not isolate the proposed restriction. A genuinely
strong free function remains as a positive contrast. The impossible-path case
now calls an actual diverging runtime helper with a False proof precondition;
it no longer confounds this issue with the existing logical-never boundary.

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

For the proposed future rule, the files illustrate initialization, preservation
and exit of `state === run(entry, traces(prefix))`. Initialization and exit
reuse premises directly; preservation assumes the run/concat lemma. These do
not verify loop annotation checking or the sequence library. A paired native
and refined indexing example now explicitly includes the optional invariant
only in the refined assumptions. It illustrates the intended distinction;
the harness does not independently test enforcement of that distinction.

View-specific proof annotations are now the required next design milestone,
with no adopted syntax or automatic classification rule. The acceptance test
is an actual [linked-list traversal](../../litmus/conditional-refinement/linked-list-hash.open.lc),
not a slice wrapper that can delegate the whole proof to a library contract.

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

The results support continuing with ordinary state-based Hash/Hasher refinements.
The owner has now adopted the general conditional-evidence rule at method and
implementation level: the first milestone confines refined-only annotations
to meta results while checking native obligations independently. Named
conditional bindings and view-specific loop annotations are the required next
milestone, not an optional indefinite deferral. The separate hashing contract
migration remains open.

Still required before claiming sound implementation:

1. Real parsing, elaboration, proof-context construction and kernel checking.
2. Native validity for every exposed view, including sealed values, resource
   obligations, retained effects and all control-flow exits.
3. Resolution based on compiler identities and receiver/type adjustments,
   preserving the selected native body across checking views.
4. Checked, cross-crate evidence registration and associated-bound forms beyond
   the directly tested associated-supertrait encoding.
5. Full native Hasher defaults/overrides, builders and standard adapter contracts.
6. A general verified catch interface and exceptional-state treatment.

The [decision record](../../issues/conditional-refinement-validity.md) records
the owner's choice and pending RFC/specification reconciliation. No normative
rule, decided litmus outcome, RFC status or trust entry changed in this record.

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
