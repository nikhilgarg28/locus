# Generic permissions and real resources: exploratory spike

Baseline: `e8a244a` (PR 28), following the owner's request to test both
permissioned pointers and a resource abstraction usable outside memory.

**Nothing here changes accepted Locus semantics or the trust model.** There is
no Locus compiler, and none of the `.lc` proof obligations has been checked.
No first-class permission sort or meta inputs are assumed. `Perm<R>` is a
sealed, non-`Copy` runtime ZST with prospective logical fields.

Read [the report](REPORT.md) for findings and question-by-question answers.
The [review follow-up](REVIEW_FOLLOWUP.md) tests Claude's weaker shared validation
and corrects the mutex result's interpretation under existing invariant rules.
[PROGRAMS.md](PROGRAMS.md) collects the annotated Locus workload in one file.
[REVIEW_PACKET.md](REVIEW_PACKET.md) combines the report, Locus source and Rust
source for a reviewer who wants one document; regenerate it with
`python3 spikes/perm-resources/validation/package_sources.py`.

## Three distinct kinds of evidence

1. `src/`: real Rust memory/IO/ownership experiments. `Perm<R>` is a zero-sized
   checking carrier. `AuditPerm<R>` is a separate **non-ZST runtime simulation**
   of generic resource operations, with explicit descriptions/identity checks.
   It grants no actual memory or file authority. The real wrappers use private
   constructors/brands; they are not verified clients of `AuditPerm<R>`.
2. `validation/algebra.py`: exhaustive checks of six small **finite** algebras
   and twelve resource/protocol experiments. Not proofs over Nat or rationals.
3. `locus/src/`: intended Locus interfaces and proof programs, with each trust
   assumption and blocked step named. Signature-only primitive declarations,
   abstract heap/file pieces and `_` holes are deliberately unresolved. The
   future-crate layout is not a claim that this is compile-ready Locus.

## Reproduce

With stable Rust, rustfmt and Python 3 on PATH:

```sh
python3 spikes/perm-resources/validation/run.py
```

This runs debug/release tests, formatting, finite algebra checks, and generated
Rust compile probes. No crates.io dependencies are used. Outputs are under
`validation/`; build outputs are ignored under `target/`.

With nightly Miri installed:

```sh
MIRIFLAGS='-Zmiri-disable-isolation' cargo +nightly miri test --manifest-path spikes/perm-resources/Cargo.toml
MIRIFLAGS='-Zmiri-disable-isolation -Zmiri-tree-borrows' cargo +nightly miri test --manifest-path spikes/perm-resources/Cargo.toml
```

Isolation is disabled only because tests use temporary files. Files are deleted
by test cleanup. In a read-only home, set `XDG_CACHE_HOME` to a writable cache
directory before Miri builds its sysroot. `validation/miri-*.log` records the
actual runs. Miri checks executed paths, not universal soundness.

## Source map

| File | Purpose |
|---|---|
| `src/lib.rs` | ZST carrier, shared/exclusive validation encodings |
| `src/resource.rs` | Generic executable audit API and three descriptions |
| `src/memory.rs` | Raw single owner, initialized-prefix buffer, two range loans |
| `src/cell.rs` | External ZST authority for UnsafeCell using a generative brand |
| `src/arena.rs` | Growing arena, explicit duplication of lower-bound handles |
| `src/file.rs` | Open, duplicate, synchronize/release, failure ownership |
| `src/protected.rs` | Native Mutex transport, poison and forgotten-guard probes |
| `locus/src/resource.lc` | Candidate generic contracts, including validation choices |
| `locus/src/slots.lc` | Corrected resource algebra, ordinary logical functions |
| `locus/src/memory.lc` | Snapshot-based memory contracts and a transfer client |
| `locus/src/arena.lc` | Handle duplication and proposed read-only bound acquisition |
| `locus/src/file.lc` | Outcome-sensitive file contracts and retry client |
| `locus/src/protected.lc` | Explicit invariant/unwind design gate |
