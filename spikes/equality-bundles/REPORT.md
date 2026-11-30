# I17 equality bundle registration: findings

The experiment supports keeping the reviewed family-wide policy. It also
confirms that ordinary Rust companion traits do not enforce it. Checked
registration must establish the wrapper obligations before publishing a bundle;
an importer cannot repair an unsound blanket certificate by withdrawing one
instantiation later.

Baseline: `a20db5a`, stacked on the mutex/resource work. The test compiler is
rustc **1.100.0 (0ef1bc386 2026-11-09)**. The question is deliberately narrower
than implementing Rc/Arc or proving their atomic/reference-count protocols.

## What ran

`python3 spikes/equality-bundles/run.py` executes:

- **11 real Rust tests**, in debug and optimized builds: all pass.
- **8 compiler fixtures:** 3 compile and run; 5 reject with the expected
  diagnostics. Two of the successful runs are deliberate counterexamples to
  inadequate certificate encodings, not successful proofs.
- **16 Python model tests:** all pass. They include an independent exhaustive
  comparison over all 16 binary relations on a two-element domain, both with
  and without native Eq, and symbolic overlap checked against finite ground
  instantiations.

There are **19 command checks** in the combined runner, including compilation,
execution, version reporting and model tests. These counts are not interchangeable
with 19 Locus programs. No Locus source or kernel proof ran. Logs and exact
commands are in [results](results/commands.json).

## The nine requested cases

| Case | Rust observation | Candidate registration outcome |
|---|---|---|
| `Bad`: eq always false, native Eq | Payload eq is false; Rc/Arc same-allocation eq is true | Withhold bundle; the independent always-false reading remains truthful |
| `f64` | Rc/Arc wrapping NaN remain unequal to themselves | Partial bundle can remain; no Eq/reflexivity evidence inferred |
| `Wrapper<T>` delegating comparison | Numeric instance compares true; NaN instance false | Generic proof uses recorded `Bundle(T)` plus native impl's `T: Eq` condition |
| Derived PartialEq/Eq struct | Structural comparison works | Admit only with field-supported law proof, not because derive ran |
| Native Eq with no certificate | Compiles as ordinary Rust | Withhold bundle, not the Rust implementation |
| Downstream Eq for `Box<Local>` | Legal; changes same-allocation Rc comparison to true | Root Local bundle must cover this obligation |
| Downstream Eq for `&Local` | Legal, with the same dispatch effect | Same root obligation |
| Downstream Eq for `Box<Box<Local>>` | Legal, with the same dispatch effect | Search nested fundamental paths |
| `Local<T>` plus Eq for `Box<Local<u8>>` | u8 instance takes shortcut; u16 does not | Withhold blanket family; a separate u16 certificate remains possible |

The real Rust tests additionally cover `&mut Local` and `Pin<Box<Local>>`.
The model uses forwarding equality for those tested wrappers as an explicit
input assumption. It does not prove their library contracts.

The family-wide cost is intentional. Rust supplies no general negative bound
that can subtract just `u8` from `Local<T>`. Report the responsible Eq impl and
offer: remove it; make comparison reflexive and certify its Eq; or publish
certificates for independently justified instantiations. Do not silently
strengthen the generic certificate's prerequisites.

## The encoding results

### A blanket companion marker is insufficient

The upstream probe publishes `T: Bundle => Box<T>: Bundle` and a generic caller.
The downstream crate gives Local its own lawful partial relation (always false),
implements the public marker, and legally adds native Eq for Box<Local>.
Everything compiles. The generic caller's claimed forwarding equation is false.

This is a separate-crate reproducer, not merely a claim about future
monomorphization. Refusing `Box<Local>: Bundle` only at a concrete use would not
fix the already-published generic implication. The chosen root obligation must
be checked before Local's bundle can satisfy that implication.

### A conditional witness signature is expressible, but incomplete

Stable Rust accepts this checking-skeleton shape:

```rust
trait Bundle: Reading {
    fn reflexivity() -> Witness<Self> where Self: Eq;
}
```

A generic function can invoke it under `T: Bundle + Eq`. An f64 bundle can still
exist without making the witness callable. The compiler rejects a caller that
has only `T: Reading + Eq`, and rejects inferring `T: Eq` from `Box<T>: Eq`.

This models only the exact-Self implication. It does **not** quantify over every
fundamental wrapping, attach a proposition to the witness, or authenticate an
implementation. The negative control implements the public trait for Bad with
a witness method that panics; Rust accepts it even with the witness constructor
private. A marker implementation therefore cannot be imported as checked law
evidence. Locus's total logical proofs and checked registration remain essential.

### Registration must retain prerequisites, identity and dependencies

The separate Python model constructs the obligations under the intersection of:

1. the candidate bundle's recorded prerequisites;
2. each overlapping native Eq implementation's conditions.

It checks the candidate's partial laws, requires an explicit matching Eq law
submission, checks its proof in that context, and rejects dependency cycles.
For Wrapper<T>, merely assuming native `T: Eq` cannot supply certified Eq laws.
The recorded T bundle supplies that implication. Extra proof requirements are
not silently added to the caller's bound.

The model rejects mismatched implementation/relation identities, missing
metadata, hidden assumptions, circular evidence, and stale imports after a
relevant Eq implementation, prerequisite or toolchain profile changes. Its
fingerprint is an input-consistency check, **not** authentication of metadata.
Library/foreign certificates receive no bypass.

## What remains undemonstrated

This is a small symbolic checker with a finite proof language, not a compiler:

- Metadata is hand-authored. The tested unary fundamental constructor names are
  a profile fixture, not Locus's semantic definition of the set. Production must
  obtain the supported toolchain's authoritative metadata, including imported
  core/alloc implementations. Nothing assumes those crates will never add impls.
- Generic root-variable blankets such as `impl<T: Eq> Eq for Box<T>` are explicitly
  rejected by the model as outside its scope. Their universal library proof,
  interaction with nominal candidates, and matching through rustc's complete
  trait system remain gates. The successful toy cases are not coverage of the
  full standard library inventory.
- Real Rust aliases, associated types, lifetimes, consts, allocator parameters,
  impl overlap/coherence and arbitrary conditions need rustc-backed normalization
  and obligation handling. The model uses first-order nominal patterns only.
- Finite truth tables are not proofs for arbitrary logical types. The model
  assumes a method's reading and wrapper forwarding have already been justified;
  it does not verify runtime bodies, snapshot adequacy, or general kernel terms.
- Proof recursion and termination are different from allowing an unjustified
  registration cycle. Only the latter is exercised here.
- The source spelling and metadata/companion encoding for the full family-wide
  condition remain open. No public marker or unexecuted witness method is enough.

No additional Miri run was needed: these programs exercise safe Rust trait
resolution and dispatch, not unsafe memory code. No active trust, spec rule,
RFC status or decided litmus outcome changed.

## Recommendation

Keep the reviewed policy and the truthful per-method readings. This bounded
spike found no reason to replace the policy with a weaker one. Record the
full metadata, proof and import work as an open implementation gate; do not mark
certificate encoding demonstrated. The next proof of that mechanism should run
against actual rustc metadata for an upstream generic library plus downstream
native impls, with kernel-checked law terms and the same counterexamples.

The I17 operation design can continue separately. Allocation identity in the
observation, agreement/readability, make_mut's three paths, returned failure
facts, Weak's empty state, and exact library trust contracts still need their
own reconciliation. This spike does not silently amend the earlier transparent
Rc/Arc snapshot policy.
