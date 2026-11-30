# I20 sealed-value interop experiment

This is an independent hand-written Rust export mirror, not generated Locus
output. Run `python3 spikes/sealed-interop/run.py` with rustc and rustfmt on PATH.
It separately compiles a sealed provider, an ordinary native client, deliberate
bad exports, and a downstream test crate. Compiler fixtures test privacy and
export shape; the bad exports show what rustc does not enforce for Locus.

No third-party dependencies, compiler implementation, new trusted facts or
decided litmus outcomes are introduced. Build products use a temporary directory.
Commands, diagnostic codes and results are retained in results/. The matching
future Locus crates are under studies/sealed-interop; nothing there imports this
experiment. See REPORT.md for findings and evidence limits.
