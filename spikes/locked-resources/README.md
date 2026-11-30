# Mutex and resource spike

[REPORT.md](REPORT.md) gives the findings and limits. The corresponding
[Locus workload](../../studies/locked-resources/README.md) is separate and
unverified; no ordinary Rust test checks a Locus proof.

The Rust crate uses native Vec and Mutex for memory safety and exclusion. It
materializes authority, fragment descriptions and instance identities so tests
can inspect the protocol. Its private edit mirror aborts on escaping unwind
and tests an invariant at runtime; Locus would erase that proof, not test it.

```sh
python3 spikes/locked-resources/validation/run.py
cargo fmt --manifest-path spikes/locked-resources/Cargo.toml --check
cargo check --manifest-path spikes/locked-resources/Cargo.toml --all-targets --offline
python3 spikes/locked-resources/validation/run_miri.py
MIRIFLAGS='-Zmiri-tree-borrows -Zmiri-seed=17' MIRI_RESULT_LABEL=miri-tree \
  python3 spikes/locked-resources/validation/run_miri.py
```

Use stable Rust for the first three commands and a nightly with Miri for the
last two. The runners record commands and versions in `validation/`. Default
and Tree Borrows runs exercise the Rust tests, not the subprocess abort probe.
The validation runner disables core dumps for that child and checks SIGABRT.
There are no third-party Cargo dependencies.
