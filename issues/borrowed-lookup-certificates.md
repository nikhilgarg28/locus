# Borrowed lookup certificates and equality policies

- **Kind:** design
- **Status:** open
- **Blocks:** certified heterogeneous HashMap/BTreeMap lookup and the first generic identity Borrow certificate
- **Rules:** `traits.equivalence`, `traits.evidence`, `traits.bounds`, `traits.impls.headers`, `models.valid`, `models.valid.captured`, `models.valid.not-assumed`, `proofs.facts.named`

## Settled direction

The owner approved [Borrowed lookup and canonical equality policies](../design/borrowed-lookup.md).
One refinement certifies the actual `Borrow` method. Independent equivalence,
hash and order laws connect observations. Hash lookup needs `BorrowEquiv` and
`BorrowHash`; tree lookup needs `BorrowOrd`, from which borrowed equivalence
follows using the existing order/equality bridges.

The designated homogeneous comparison exposes `PartialEq::equiv`, symmetry
and transitivity on all snapshots; `Eq` adds reflexivity of the same relation.
The library policy `EqOf<T>` delegates to those certificates. Standard-shaped
runtime collections use `EqOf<K>`, and the borrowed equivalence policies default
to `EqOf<Self>` and `EqOf<Q>`. Logical collection policies remain explicit.

The optional lawful-extension helper is ordinary logical library code with
checked lemmas. Snapshot adequacy and its chosen domain remain prerequisites;
using a stronger predicate does not strengthen the borrowing law's validity
premises. The existing named logical condition rule supplies branch proofs for
a proof-taking variant; that rule is not an unresolved design question.

## Required work

1. Reconcile RFCs 0006/0007, their rules, and affected examples. Preserve the
   exact native implementation reference and static view selection. Specify
   logical bounds on trait parameters without strengthening runtime bounds.
   Do not infer runtime facts from an uncertified `std::PartialEq`/`std::Eq`.
2. **First test:** register the identity projection and certificate on core's
   existing `Borrow<T> for T`, under the relevant `T: Snapshot + ?Sized`
   evidence. Exercise generic downstream callers, `str`, and ordinary Rust
   clients. No regenerated blanket impl, public certificate constructor, or
   trust disguised as a marker implementation. Distinguish body proof from a
   designated trusted adapter and list any proposed adapter in the proper RFC.
3. Check `EqOf<T>`'s nominal logical representation and conditional law
   implementations across crates, aliases, unsized types and lifetimes.
   Missing equality evidence must disable certification without breaking an
   otherwise legal Rust call. Complete the default/override contracts, including
   `ne`, and separately reconcile heterogeneous comparisons.
4. Implement and kernel-check extension agreement, symmetry, transitivity and
   optional reflexivity lemmas from restricted laws. Preserve partial
   equivalence on non-reflexive valid values. Validate the higher-order encoding
   if a relation takes explicit domain proofs. Use `if both: ...`, not an
   assumed extension of unnamed-condition evidence.
5. Certify the inventory in the design note only as snapshot and underlying
   operation support exists. Account for `Cow`'s owned branch, actual native
   defaults and bounds, and vector/slice batch hashing. Preserve standard
   coherence and existing implementations.
6. Implement the approved [StableSnapshot requirement](../design/stable-snapshots.md)
   on certified operations for keys, queries and builders where needed, and
   prove collection encapsulation and observation-preserving restructuring.
   Pointwise lawful comparison and hashing do not establish stability. The
   [derivation issue](stable-snapshot-implementation.md) tracks encoding and
   normative migration; the architectural choice is settled.

## Adversarial workload

- Correct projection plus mismatched native method: reject certification.
- Projection preserving but not reflecting equivalence: reject map compatibility.
- Case-insensitive owned key versus ordinary `str`: no default borrowed
  equivalence certificate unless the selected relations really agree.
- Matching projection/equivalence but salted hashing: reject `BorrowHash`.
- Matching equality but reversed borrowed order: reject `BorrowOrd`.
- Queries outside the projection's image: ordinary misses or matches according
  to query equivalence, with no surjectivity assumption.
- Unit-only snapshots with payload-sensitive equality: reject correspondence.
- Lawful extension on a stricter predicate: require the separately stated
  structural-validity borrowing laws, with no implicit stronger premise.
- Partial equivalence: valid non-reflexive inputs remain non-reflexive.
- Native key mutation affecting placement: require a stability/restoration
  protocol; irrelevant cache changes need not be prohibited.

The old [borrow-bridge spike](../spikes/borrow-bridges/README.md) supplies useful
counterexamples, not implementation evidence for the new certificate registry.
No new Locus program or kernel proof is claimed checked by this design record.

## Log

### 2026-11-28, borrowing design approved for recording on PR #27

The owner agreed with snapshot adequacy, the domain qualification and the
optional helper, and supplied the final design list:

> The borrowing design is ready to record as Codex listed it:
> one refinement of Borrow, with separate laws for equivalence, hashing and ordering;
> EqOf<K> as the policy for standard-shaped runtime collections;
> equality laws over every snapshot, with the optional extension helper;
> the identity certificate Borrow<T> for T as the first test.

Checked `proofs.facts.named`: RFC 0003 already specifies positive/negative
branch evidence for named logical conditions. Recorded the design, exact
remaining gates and first test without changing existing normative outcomes,
RFC status or trust. The architectural choice is settled; this issue tracks
its implementation and normative reconciliation.

### 2026-11-28, shared-access stability approved

The owner requested publication of StableSnapshot after review of recursive
bounds, missing concrete evidence, diagnostics and public compatibility.
Linked the approved property and its implementation gates. Query and builder
requirements accompany stored-key requirements where contracts need them;
container declarations remain unchanged. Wrapper correspondence, native-map
restoration and unwind obligations remain separate.
