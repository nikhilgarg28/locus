# StableSnapshot derivation and certified collection bounds

- **Kind:** design
- **Status:** open
- **Blocks:** generic snapshot framing for certified keys, queries and builders
- **Rules:** `models.snapshots`, `models.snapshots.cut`, `models.capture.footprint`, `models.frozen-data`, `traits.evidence`, `traits.bounds`

## Approved direction

The owner approved [StableSnapshot](../design/stable-snapshots.md) as a
compiler-derived shared-access property, required by certified operations for
keys, borrowed query types and builders where their contracts need it. Runtime
container declarations remain free of this new bound. Observer-specific
stability is later permission work; universal snapshot stability is not adopted.

## Required implementation and reconciliation

- Derive availability, capture recipes and stability conditions together, but
  preserve their distinct conclusions. Follow cuts, barriers and actual logical
  field observations; do not classify by snapshot result type alone.
- Normalize recursive conditions before emitting ordinary Rust impls. Omit
  implementations for known unstable concrete types. Unsupported inference
  removes certification, not ordinary Rust usability or an available Snapshot.
- Validate checked metadata across crates, generic constructors, associated
  types, aliases and lifetimes. Protect evidence from forged marker impls.
- Give component paths and distinguish instability, missing evidence and
  inference limitations. Preserve public compatibility promises.
- Add the bounds to the appropriate native/refined collection contracts,
  including queries and returned borrowed views. Combine builder stability with
  its initial-state contract; do not strengthen ordinary native interfaces.
- Prove the connection between shared-access stability, encapsulated stored
  keys and observation-preserving moves. Keep wrapper correspondence, mutable
  native-map restoration and exceptional-state obligations separate.
- Reconcile RFCs/spec rules with decided examples before claiming migration.
  Do not infer acceptance of the new property from the Rust marker probes.

The [probe report](../spikes/stable-snapshot/README.md) records six selected Rust
encodings. Their result is not an implemented capture analysis or a kernel proof.

## Log

### 2026-11-28, owner requests publication on PR #27

After review of the bounds on keys/queries/builders, capture recipes, recursive
normalization, concrete failure, diagnostics and public compatibility, the owner
said:

> Please commit it and add to PR in background.

Recorded option A and its remaining implementation gates, and published the
small Rust probes. The simultaneous model-default question is tracked separately
so this decision does not implicitly choose trait observation domains or change
capture defaults. No new external stability fact is trusted by this record.
