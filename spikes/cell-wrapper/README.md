# Permission-controlled Cell experiment

Read [REPORT.md](REPORT.md) for findings and limits. The primary Locus API is in
[the independent future crate](../../studies/cell-wrapper/README.md).

The executable crate uses only safe Rust `std::cell::Cell`. It tests an external
non-`Copy` zero-sized permission with an invariant generative lifetime. It does
not implement Locus's logical resource algebra or check any proofs.

```sh
python3 spikes/cell-wrapper/validation/run.py
cargo fmt --manifest-path spikes/cell-wrapper/Cargo.toml --check
python3 spikes/cell-wrapper/validation/run_miri.py
MIRIFLAGS=-Zmiri-tree-borrows MIRI_RESULT_LABEL=miri-tree \
  python3 spikes/cell-wrapper/validation/run_miri.py
```

The Miri runner needs a nightly toolchain with Miri and rust-src selected in PATH
and a writable `XDG_CACHE_HOME`. The recorded metadata gives the actual versions,
commands and flags. No downloaded dependency is required by the experiment.
