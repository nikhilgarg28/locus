# StableSnapshot lowering probes

Six small ordinary Rust programs test the encoding discussed in the
[approved design](../../design/stable-snapshots.md). Run with Python 3 and rustc:

```sh
python3 spikes/stable-snapshot/run.py
# Or select a toolchain explicitly:
python3 spikes/stable-snapshot/run.py --rustc /path/to/rustc
```

The runner records diagnostics and compiler version in `results/`, puts binaries
in ignored `target/`, and fails if a program has an unexpected outcome. The
checked-in run used rustc 1.100.0 (0ef1bc386 2026-11-09). All six expectations
matched: three compile and run, three fail with the expected diagnostic.

| Case | Expected and observed | Consequence |
|---|---|---|
| `naive_recursive` | E0275 | A field-bound cycle is not an ordinary-trait derivation strategy. |
| `naive_unstable_concrete` | E0277 at the unused impl | A false concrete bound cannot defer the problem until a use. |
| `normalized_recursive` | Compile and run | Independent parameter bounds admit stable elements and retain ordinary use and Snapshot for unstable elements. |
| `normalized_unstable_leaf` | E0277 at the request | Normalized bounds still reject a missing leaf prerequisite. |
| `omit_impossible_impl` | Compile and run | Omitting StableSnapshot preserves the ordinary type and its Snapshot. |
| `barrier_without_payload_bound` | Compile and run | An unconditional barrier encoding need not bound its hidden payload. |

The traits here are deliberately empty stand-ins. This does **not** implement
Locus, generate recursive capture recipes, protect certificates, model heap
interference or prove semantic stability. The successful normalized impl is
written by hand. Cross-crate recursive metadata, associated types, polymorphic
recursion and lifetime erasure remain implementation gates. The barrier probe
shows Rust typing only; its semantic justification comes from the existing
language-defined Unit snapshot rule.
