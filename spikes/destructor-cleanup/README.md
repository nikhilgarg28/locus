# Destructor and in-place permission spike

Baseline: `9e32a8d` (RFC 0009 on PR 30). Exploratory only: no compiler, accepted
semantic rule, or active trust entry is added. Nothing outside this directory
may depend on its code.

- [Current shape/content follow-up](SHAPE-CONTENT.md)
- [First-round destructor report](REPORT.md)
- [Annotated target Locus programs](PROGRAMS.md)
- [Review packet: report, Locus programs, and executable Rust](REVIEW_PACKET.md)
- [Raw validation results](validation/results.json)

The follow-up finds a higher-order diagonal in the proposed global historical
lookup. Its generic content bridge is marked refuted; the unconditional base
shape/destruction direction and first-order tests remain useful.

The Rust crate tests actual destruction, allocation release and ownership
encodings. `locus/` is a separate future Locus crate plus independent candidate
fixtures. Those sources are **not compiled**. The finite resource model and
terminal-phase interpreter test explicitly encoded candidate rules, not those
sources and not the Locus compiler.

## Reproduce

No third-party Rust or Python packages are needed. With stable Rust and Python 3
on PATH:

```sh
python3 spikes/destructor-cleanup/validation/run.py
python3 spikes/destructor-cleanup/validation/package_sources.py
```

The subprocess runner disables core dumps. It checks two SIGABRT outcomes and
kills the divergence probe after two seconds; a timeout is a bounded observation,
not a proof of divergence.

With nightly Miri installed, use separate target directories:

```sh
MIRIFLAGS='-Zmiri-disable-isolation' CARGO_TARGET_DIR=spikes/destructor-cleanup/target/miri cargo +nightly miri test --lib --manifest-path spikes/destructor-cleanup/Cargo.toml
MIRIFLAGS='-Zmiri-disable-isolation -Zmiri-tree-borrows' CARGO_TARGET_DIR=spikes/destructor-cleanup/target/miri-tree cargo +nightly miri test --lib --manifest-path spikes/destructor-cleanup/Cargo.toml
```

This workspace invoked the installed nightly cargo/miri via PATH and
RUSTUP_TOOLCHAIN, and reused the earlier spike's Miri sysroot cache. The logs in
`validation/` preserve the observed results. Default Miri and the explicit Tree
Borrows flag are reported by those exact names.

## Boundaries

- The unsafe bridge is private. Public owners enforce Rust safety through their
  representation; no Locus proof justifies a Rust unsafe block here.
- Token operations are erasure/typing stubs. They do not check descriptions,
  instance identity, compatibility, or the resource correspondence theorem.
- Audit state exists only in Rust tests, except the clearly labeled arena audit
  mirror. It does not make permission descriptions runtime data in the design.
- All candidate `.lc` outcomes are proposals. The abstract phase interpreter
  consumes hand-authored IR; it does not parse or verify those programs.
- The Locus physical interfaces contain explicit placeholders and proof holes.
  The follow-up separates unconditional destruction from StableSnapshot-dependent
  contents. Its complete resource algebra, historical interpretation and actual
  Locus checking remain design/implementation gates.
