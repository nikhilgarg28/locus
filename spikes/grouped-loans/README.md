# Grouped-loan boundary controls

Small safe-Rust controls supporting the proposed
[grouped-loan sequence](../../design/grouped-mutable-loans.md). No Locus
compiler, final-value elaboration or proof certificate is tested here.

From the repository root:

```sh
rustc --edition=2024 --test spikes/grouped-loans/boundary_tests.rs -o /tmp/locus-grouped-loans
/tmp/locus-grouped-loans
```

Run on 29 November 2026 with rustc 1.100.0 (0ef1bc386 2026-11-09): **9 tests
passed**. The two .open Locus boundary programs are included as Rust because
their bodies use only ordinary Rust; this does not decide their Locus proof
questions. The other controls exercise yielded references after iterator drop
and forget, remainder transfer, iteration from both ends, early enumerate exit
and unequal-length zip. No Miri or Locus proof checking was run for this probe.

The important negative control is a carrier destructor that writes through its
stored iterator after the carrier's last explicit use. It does so on normal
scope exit and unwind cleanup. That refutes resolution at last textual use;
it does not refute analysis that correctly includes implicit accesses.
