# Historical content certificates over unbounded native storage

- **Kind:** design
- **Status:** open
- **Blocks:** a verified shape/content memory bridge with generic native destruction
- **Rules:** `contracts.final.pending`

## Scope

The [shape/content spike](../spikes/destructor-cleanup/SHAPE-CONTENT.md) explores
base permissions carrying initialization and version labels for every native T,
with optional historical snapshots available under T:StableSnapshot. The owner
has authorized the experiment, not an active trust entry or a completed kernel
interpretation.

The base owner's invariants and Drop use no T:Snapshot bound. A conditional
content observer decodes recorded stamps using a readiness certificate from the
protected physical correspondence invariant. No duplicate contents sequence is
needed for that minimal observer. This narrows
[resource-native-drop-evidence](resource-native-drop-evidence.md), without closing
it or the general conditional-storage work.

## Blocking counterexample found by the extension

The unrestricted global lookup/recording proposal is inconsistent for a stable
payload with a logical function field. Define `d(v)` as zero on None and as
`stored<Payload>(v).f(v)+1` on Some. Writing `Payload{f:d}` with the promised
certificate gives a version k with `d(k) = d(k)+1`. Freshness, optional lookup,
StableSnapshot and final-value restrictions do not block it: no loan is involved.
The [source counterexample](../spikes/destructor-cleanup/locus/content-cases/higher_order_diagonal.lc)
is annotated but not compiled. Its mathematical contradiction and the diagnostic
recursive-evaluation failure mean a generic bridge must NOT be designated as
written.

The preferred next experiment is explicit frozen typed content observations,
whose type dependencies participate in ordinary positivity/termination checks.
A universal opaque world key is insufficient. Conditional storage may remain
necessary. Precisely restricted first-order contents or typed version schemes
are alternatives, not approved solutions.

## Questions the design must answer

- Give `stored<T>(v) -> Maybe<Snap<T>>` an immutable interpretation. A growing
  diagnostic table records newly known equations, not changes from None to Some.
  Valid snapshots of empty types cannot be manufactured from an unrelated stamp.
- Define generativity across allocation/loan history, including retired IDs,
  and type/lifetime indexing. Ordinary `mint` has no uniqueness guarantee.
- Prove that every exposed Some equation has a valid actual observation and
  remains consistent with prior equations. The same established stamp cannot
  acquire incompatible content equations.
- Specify protected authoritative state so all permitted client generic updates
  preserve physical correspondence. Compatibility with one sampled frame in a
  finite model does not prove preservation against every frame.
- Restore a mutable slot's new stamp only at original-loan completion, accounting
  for reborrows, replacements, unwind and forgotten references. No early ordinary
  meta witness may expose future content through stored; no Rust guard Drop may
  be required for logical restoration.
- Give a source/registration form for conditional certificates on the same native
  primitive and a bound-free capture recipe for its pointer/allocation descriptor.
- Decide the readiness interface for pure observers of hypothetical snapshots.
  The candidate runtime `certify_contents` can return a proof for a live owner,
  but a pure Model cannot call it. The first minimal owner need not store a
  conditional proof field; this does not settle every total Model signature.

## Acceptance workload

- One unconditional Drop implementation handles a closure, a foreign native type,
  and a zero-length buffer of an empty type.
- The same primitive implementation has content contracts for u32, with no
  conditional fact used to discharge native resource obligations.
- Stored returns no extractable snapshot for an empty/unrelated type without
  appropriate evidence; hypothetical Init(v) does not imply content readiness.
- Pending final stamps are rejected as data through helper calls/aliases/inference
  but allowed inside proofs; old historical snapshots remain usable.
- Forged client versions, live-slot clearing and address-reuse attacks fail.
- Native validity, borrow resolution and conditional certificate elaboration are
  checked mechanically in Locus, not just represented in a Rust/Python model.

## Log

### 2026-11-29, PR 31 shape/content extension

After review of the proposed stamps, the owner said:

> Go for it

The follow-up uses Maybe-valued historical observations, leaves future stamps
inside final-value proofs, and retains protected physical authority. Rust/Miri
and finite diagnostic results are in the spike; no Locus source was compiled.
The experiment also identified the distinction between an unknown historical
binding and a logical None equation. This issue records the remaining semantic
and implementation obligations rather than declaring the representation settled.

### 2026-11-29, higher-order diagonal during the same extension

The first-order model passed, but extending its payload to a logical function
exposed the diagonal above. The corresponding Rust/Python recursion failure is
only a diagnostic; the logical equation is the soundness argument. The generic
content candidate is now explicitly marked refuted. Base shape/destruction and
the native one-word owner results remain valid within their reported scope.
