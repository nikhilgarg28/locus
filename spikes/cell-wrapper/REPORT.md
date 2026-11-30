# Permission-controlled Cell: results

Prepared 2026-11-29. Baseline: `babec0b`, on the proposed permission-core branch.
The owner asked to build a stdlib wrapper and authorized a spike.

**Result:** an external affine ZST permission is a useful foundation for a Cell
wrapper. Shared cell aliases work; get shares the permission and replace borrows
it exclusively. The running Rust wrapper needs no unsafe code. Turning its
results into Locus proofs still requires the proposed authenticated physical
bridge and conditional-content implementation; tests do not establish those.

The [candidate stdlib source](../../studies/cell-wrapper/README.md) contains real
Locus-style contracts, logical functions and wrapper/client bodies. Its primitive
interfaces are explicitly unimplemented schemas. The [reading packet](../../studies/cell-wrapper/PROGRAMS.md)
includes every annotated Locus source. Nothing is claimed as Locus-checked.

## 1. A small wrapper, two deliberately different interfaces

The proposed Locus interface returns a first-class cell/permission pair. Calls
carry evidence that the permission belongs to this cell:

```locus
let (c, mut p) # { bound: b, stored: initial } = Cell::new(3_u32);
let a = &c;
let b_alias = &c;
let old # { bound: b, stored: written, previous: previous } =
    a.replace(&mut p, 7, b);
let n # { read: read } = b_alias.get(&p, b);
// written + read imply snap!(n) === snap!(7_u32), then n === 7 in the model.
```

This is logical identity evidence, not a runtime integer ID. The permission is
an ordinary runtime argument, not a proof or a meta result. Old observations are
copyable, but do not grant authority to operate on the cell.

The executable Rust mirror instead offers:

```rust
with_cell(3_u32, |cell, mut permission| {
    let a = &cell;
    let b = &cell;
    assert_eq!(a.replace(&mut permission, 7), 3);
    assert_eq!(b.get(&permission), 7);
});
```

It uses an invariant scoped lifetime to encode the identity. Neither cell nor
permission can escape that fresh scope. This gives an ordinary safe Rust API,
but is **not evidence that the first-class Locus signature erases to this API**.

## 2. The export limit is real

A non-Copy ZST with no brand stops duplication; it does not stop using a token
for the wrong cell. The runnable `erased_identity_negative_control` compiles and
mutates the wrong cell when the identity proof is simply absent. Private token
constructors do not prevent mixing two legitimate tokens of the same type.

The existing proof-input export restriction is therefore necessary. Choices
for ordinary Rust callers remain: a scoped brand as tested, a checked runtime
identity, or an interface owning the cell and its permission together. This
spike does not loosen export rules or choose a universal solution for arenas.

## 3. The minimum proof bridge

The proposed designated operations are new, get, replace, consuming extraction,
and destruction/retirement. They must relate the real Cell to protected resource
authority plus an exclusive authenticated fragment. Frozen typed descriptions
are explicit values; there is no `stored(id)` logical oracle.

- The cell root's snapshot does not reveal the changing payload.
- The fragment's conditional snapshot describes the current payload under
  `T: StableSnapshot`. A total observer returns `Maybe<Snap<T>>`, including None
  on hypothetical empty descriptions. Live full pairs give Some.
- Generic creation at a fresh unrelated resource instance cannot forge physical
  authority. Nor may ordinary wrapper code write arbitrary contents into a record
  and call it a certificate.
- Pure clients read only supplied frozen descriptions. Expanded positivity and
  the joint consistency review remain requirements for higher-order payloads.
- No bound on T is needed to name, move, replace or destroy the runtime container.
  `get` additionally needs Copy. Typed observations are conditional evidence.
- A surviving token after the cell is dropped cannot access memory: operations
  require a live cell handle too. Its existing observations remain historical.
  The physical bridge still owes correct retirement/accounting for this path.

This belongs in RFC 0009's proposed memory bridge, not in active TRUST.md. A
later implementation can discharge more of it from certified std Cell methods;
private fields and a ghost shadow alone cannot prove the correspondence.

## 4. Interop and failure behavior

`replace` moves the new value in and returns the old value without dropping it.
That is the smallest useful mutation primitive. The Rust `set` is ordinary
library code: `drop(replace(...))`. If the old destructor panics, the replacement
has already committed. Tests catch that panic, read the new value, mutate again,
and check all payloads were dropped exactly once.

The caller receives no success certificate on an unwind. The bridge must keep
its authority/content correspondence valid nevertheless. This is not a general
exceptional-contract feature. The Locus workload initially exposes only the
base set contract; a typed set contract needs the ordinary destructor/frame
argument as well as the replacement equation.

No borrowed `&std::cell::Cell<T>` escapes. A negative control shows that such an
alias makes an ordinary maintained shadow stale. Another forgets a restoration
guard and shows that Drop cannot repair it. The Rust mirror permits consuming
`into_std` and `with_std_cell` to regain a fresh branded pair; arbitrary native
mutations in between carry no old content certificate. Typed Locus contracts
for that handoff are not supplied by this workload.

Neither the cell nor the permission is Sync; no unsafe auto-trait implementation
is present. A matched pair with Send payload can move to a scoped thread. This
does not establish shared-state synchronization, RefCell or Mutex invariants.

## 5. Executed validation

`validation/results.json` records the stable compiler and every probe command.

- **19 Rust tests pass in debug and release.** They include shared aliases,
  saved old values, non-Copy and non-static payloads, closures, moves, nested
  cells, consuming native round trips, forgotten permissions, ZST payloads,
  Send restrictions and panic/drop order. One test exhausts all **1,024**
  length-five histories of read/replace(0)/replace(1)/replace(2).
- **15 compile-boundary probes match their expected outcomes:** 12 rejections
  and three accepted/executed programs. Rejections cover wrong-cell brands,
  overlapping token borrows, moved/forgotten/consumed tokens, constructor/raw
  access, Copy, Sync, non-Send payloads and scope escape. The accepted negative
  control intentionally demonstrates wrong-cell use without a brand.
- Layout tests find zero bytes for the permission and equal size/alignment for
  the wrapper and std Cell in the tested u32/aligned-payload cases. This is a
  measured representation result, not a universal ABI or assembly-cost claim.

- **Miri passes the same 19 tests** with its default alias model and with
  `-Zmiri-tree-borrows` on nightly 1.102.0 (739adecd4, 2026-11-24). Exact versions
  and flags are in `validation/miri-{default,tree}.json`. The first setup attempt
  failed because its cache directory was read-only; setting a writable
  `XDG_CACHE_HOME` fixed it. The failure log is retained. No sanitizer run was
  needed for this entirely safe-Rust mirror.
- **Future crate layout:** six layouts, 50 declared modules; paths only, no Locus
  parsing or proof checking. Repository check reports 178 rules, 791 litmus
  examples and two pre-existing missing-near-miss warnings.
- `cargo fmt --check`, `RUSTFLAGS='-D warnings' cargo check --all-targets`, and
  `cargo xtask site` pass. Clippy was attempted but is not installed in the
  available stable toolchain; no Clippy result is claimed.
- A fresh adversarial review found no must-fix issue, independently reran the
  19 debug tests and all 15 boundary probes, and retained the explicit bridge,
  conditional-storage and export gates. This was a design/code review, not a
  kernel proof of the proposed contracts.

## 6. Recommendation and remaining gates

The owner subsequently adopted this wrapper as the first I14 library target: external permission,
shared Copy read, replacement, consuming extraction, explicit identity and no
unrestricted native alias. Implement the proof bridge before claiming last-write
proofs. Keep RefCell/Mutex acquisition and general shared invariants separate.

The first-class identity/export choice, conditional content storage, protected
base/final-field projections, authenticated bridge, proof completion and compiler
integration remain gates. The scoped Rust mirror does not resolve them. This
workload needs no new linear logical sort or meta-input mechanism.

**Decision follow-up:** I14 is closed for architecture. Reuse fresh authenticated
resource creation for the pair's logical identity. Nat labels are copyable;
authority remains in the non-Copy token. Ordinary weak mint is unchanged and
does not provide freshness. The resource Loc API is not replaced by this
decision. Integration gates move to resource-physical-bridges; I15's dynamic
RefCell-style guards are the next discussion. No new tests or proof results
are implied by recording the decision.
