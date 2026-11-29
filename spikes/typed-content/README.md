# Explicit typed content and unconditional destruction

Baseline `8f55561`, extending PR 31. This experiment follows the owner's decision
to keep base ownership/initialization independent of observation and use explicit
typed contents rather than a universal global lookup. No compiler implementation
or active trust entry is added.

- [Report](REPORT.md)
- [All annotated Locus sources](PROGRAMS.md)
- [Results](validation/results.json)

The Rust crate tests nominal conditional storage and borrow/type encodings. It
reuses the earlier spike's private runtime owner; nothing outside spikes depends
on either implementation. Ghost stubs carry no values and establish no proofs.
The Python model uses explicit frozen data and hand-written type expressions;
it is not a Locus parser, positivity checker or soundness proof. Target Locus
sources remain annotated, unchecked workloads.

Run `python3 spikes/typed-content/validation/run.py` with Rust and Python 3 on PATH.
For Miri select a nightly toolchain with Miri, then run
`python3 spikes/typed-content/validation/run_miri.py`. Use
`MIRI_RESULT_LABEL=miri-tree MIRIFLAGS=-Zmiri-tree-borrows` for the Tree Borrows run.
The logs and `validation/miri-*-metadata.json` record the actual command,
toolchain and flags used in this workspace.
