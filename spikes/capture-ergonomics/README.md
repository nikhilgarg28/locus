# Capture encoding and semantic probes

Companion to the [paired Locus workload](../../studies/capture-ergonomics/README.md).
Run with Python 3 and a recent rustc:

```sh
python3 spikes/capture-ergonomics/run.py --rustc /path/to/rustc
```

The recorded run used rustc 1.100.0 (0ef1bc386 2026-11-09). **30/30 Rust
expectations matched and 11 finite semantic examples passed.** See
[summary.json](results/summary.json) and per-case logs in `results/`.
Logs normalize workspace paths and trailing whitespace; diagnostics otherwise
retain the compiler's text.

## Rust encodings: ten cases

| Case | Observed result | What it establishes |
|---|---|---|
| projection_inference | E0283 | `Snap<T>` and expected model result cannot generally recover T |
| projection_explicit | Compile/run | Explicit T or a typed source place resolves the ambiguity |
| conditional_bounds | Compile/run | Native-only equality and collections coexist with conditional model evidence |
| missing_model | E0277 | Snapshot evidence does not silently provide Model |
| partial_capture | Compile/run | A supported field can be captured without capturing its callback-containing parent |
| whole_capture | E0599 | Requiring whole-parent capture introduces the missing generic prerequisite |
| snapshot_only | Compile/run | A representation-only generic helper can require Snapshot, not Model |
| final_token | Compile/run | A typed non-borrowing future token avoids rereading the suspended parent |
| associated_where | E0277 (also E0369) | A trait-level associated-type where clause is not enough to spare callers its repetition |
| associated_supertrait | Compile/run | An associated-type supertrait bound propagates this evidence in the tested shape |

These are ordinary Rust stand-ins. They do not generate/protect Locus evidence,
validate model laws, encode recursive snapshots, verify permissions, or associate
a future token with a real loan. The final token would be forgeable/useless as
a semantic authority in plain Rust; only its non-borrowing typing shape is tested.

## Lexer: ten forms in each of editions 2021 and 2024

A token-tree macro consumes and discards the proposed spelling. This isolates
what reaches a macro before a Locus parser could run.

- `x#`, `x#.len()`, `x#[i]`, `p.field#`: rejected as reserved prefixes.
- `x #.len()`, `(x)#.len()`, `final!(x)#`: accepted by the lexer/macro.
- `r#type#`: accepted; raw identifiers are a special lexical case.
- A meta result containing `@(r# === self#)` fails lexically; the spaced
  `@(r # === self #)` reaches the macro.

Success is NOT a test of Locus grammar or type checking. The lexer treats `r#`
as the beginning of a raw string, explaining that diagnostic. Logical versus
runtime contexts do not affect this earlier phase. Compact source can be
supported by a Locus lexer/preparser, but not directly inside the current
`locus!` stage as written. A preparser would need source maps and careful handling
of strings, raw identifiers and other macros; blind textual substitution is not
an implementation.

## Finite semantic examples: eleven cases

The Python examples demonstrate specific values, not universal theorems:
positive/negative/antecedent snapshot equality versus model equality;
normalizing field projections; the type of a projected primitive; one
deterministic model-preservation example; equivalence versus sameness;
case-insensitive map policy; IEEE NaN versus encoding sameness; pop/restore.
Python strings/fractions/tuples serve only to compute the examples. They are not
the proposed representation of Locus Map, Float or snapshot types.

No Locus program was parsed, type checked or kernel checked. No user study,
runtime performance comparison, full macro lowering or cross-crate derive was
performed. The checked-in diagnostics and source are the evidence, not the
number of passing cases.
