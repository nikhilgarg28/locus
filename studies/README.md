# Locus workloads

These are future compiler workloads, not decided litmus outcomes or implementations
of the standard library. They retain open proof obligations and explicit primitive
interfaces. Nothing here imports executable code from `spikes/`; the Rust mirrors
are independent experiments, not implementations used by these Locus modules.

- [Standard library study](stdlib/README.md): logical Seq/Map, permissions,
  native and wrapped collections, ownership/interior-state interfaces and clients.
- [Mutable-loan study](mutable-loans/README.md): the worked invariant-preserving
  native Vec acquisition and its support interface.
- [Conditional-refinement study](conditional-refinement/README.md): generic
  contract views, native Hash/Hasher signatures and candidate rejection cases.
- [Capture ergonomics study](capture-ergonomics/README.md): fourteen paired
  workloads comparing model-default with snapshot-default plus postfix `#`.
- [Permissioned cell study](cell-wrapper/README.md): a candidate stdlib wrapper,
  conditional content contracts, shared-alias clients and explicit bridge gates.
- [Locked resource study](locked-resources/README.md): a candidate grow-only
  buffer, external lower-bound fragments, mutex recovery and condition waits.
- [Sealed Rust interop study](sealed-interop/README.md): a Locus provider,
  ordinary Rust intermediary, Locus client and negative boundary workloads.

Each workload has Cargo manifests following the intended crate shape. Locus
roots use `.lc`; the sealed-interop intermediary is ordinary `.rs` source.
The compiler and required library support do not exist yet;
ordinary Cargo/rustc cannot compile these sources. Complete the recorded OPEN
obligations and replace interface-only declarations with checked implementations
before claiming a runnable verified crate. `check_layout.py` checks only paths
and module wiring; it never reports proof acceptance.
