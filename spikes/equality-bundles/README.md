# Equality bundle registration spike

A focused I17 experiment: can the proposed generic comparison bundle account
for std Rc/Arc's native-Eq shortcut without withdrawing evidence at
monomorphization? This is a design experiment, not compiler implementation.

- [Findings and limits](REPORT.md).
- [Real Rust dispatch/coherence tests](rust/runtime.rs).
- [Separate-crate probes and negative controls](rust/cases/manifest.json).
- [Finite registration model](model.py) and [tests](test_model.py).
- [Candidate Locus clients](locus/clients.open.lc), uncompiled and outside litmus.
- [Recorded command results](results/commands.json).
- [Implementation gate](../../issues/equality-bundle-registration.md).

Run with a supported Rust toolchain and Python 3 (no Python dependencies):

```sh
python3 spikes/equality-bundles/run.py
```

`RUSTC` may select another compiler. The runner compiles in a temporary directory,
runs the runtime tests with and without optimization, checks expected rustc
diagnostic codes, runs the independent Python model, and records logs. The
committed run uses rustc 1.100.0; it does not assert what an untested toolchain
does. Models and fixtures introduce no active trusted entry. Nothing outside
`spikes/` imports this code.
