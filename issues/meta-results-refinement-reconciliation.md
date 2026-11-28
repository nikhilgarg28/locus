# Meta results and refinement reconciliation

- **Kind:** design
- **Status:** open
- **Blocks:** reconciling RFCs 0006 and 0007 and implementing native-shaped methods with logical results
- **Rules:** `contracts.calls.unrelated`, `contracts.final.pending`, `runtime.proofs.assigned`, `runtime.try`, `traits.impls.conform`, `traits.evidence`, `traits.bounds`, `traits.names`, `traits.operators`, `traits.dyn`, `traits.laws.provided`, `logic.boundary.calls`, `export.plain-interface`, `export.traits`

## Scope

The owner approved the [meta-results and trait-refinement design](../design/meta-results-and-refinement.md) on 28 November 2026. This issue tracks its reconciliation into the repository. The canonical note is a design record, not a claim that its rules have already replaced the specification or that its examples compile. RFCs 0006 and 0007 remain drafts. This publication changes no decided litmus outcome, trust entry or compiler code.

The settled direction is a `#` meta result containing logical witnesses and proofs, either positional or named; anonymous direct proof results; static selection of a refinement contract for each call; one native implementation with checked certificates; and conservative export to ordinary Rust. Assignment to existing mutable locals keeps the existing mutable-proof templates and value-version rules. Pure meta initializers cannot erase an effectful proof-producing call.

Keep the existing issue histories and decisions. Reconciliation must identify each changed rule and decided example explicitly, with the owner's authorization and the required expectation-change label. It must not treat this note as permission to weaken an obligation, admit a new axiom, or silently broaden export.

## Required reconciliation

| Area | Work required before claiming migration |
|---|---|
| RFC 0006 and trait rules | Define refinement declarations, inherited meta entries, complete trait-reference identity, evidence, source lookup and static selected views. Preserve Rust selection of the runtime implementation. |
| RFC 0007 and library bridges | Reconcile the provider and twin-method presentation with contracts on the actual native method. Inventory which existing laws become refinements, which remain ordinary logical traits and which still require an adapter. Preserve the adopted I04 hashing requirements until their integration is specified. |
| Contracts and runtime proof context | Specify dependent result records, hidden witness bindings, anonymous direct proofs, normal-return obligations, branch scope and versioning. Keep pending `final!` restrictions and the existing acquisition protocol. |
| Mutable assignment | Elaborate named and positional assignment to existing locals, evaluating the right-hand side once and checking fixed proof templates at the resulting versions. Preserve Rust drops and unwinding; reject duplicate destinations and defer non-local destinations. |
| Lowering and export | Describe evidence registration and cross-crate identity, conditional certificates for derives and hand-written implementations, logical result erasure, and eligible ordinary runtime views. Check native validity under original bounds; retain protection against exposed proof inputs, public required Locus bounds and forged callback evidence. |
| Existing RFCs and workloads | Inventory references in RFCs 0001–0005 and 0008, the specification, collection signatures, examples and studies. Update only affected material and record each changed expectation; retain historical decisions with explicit supersession where appropriate. |

## Open integration gates

- **I04, hashing through the native signature.** Keep `Hash::hash<H: Hasher>(&self, state: &mut H)`. Specify how its body obtains the controlled sink, how the trace identifies that invocation, and how the meta result certifies actual writes. A freely assignable ghost log is not evidence of emission. Preserve shared events, designated leaf and builder trust entries, the failure restriction, and the separation of trace emission from `EquivHash`. No sink-acquisition API or new trust entry is adopted by the note.
- **I08b, borrowed lookup certificates.** The owner approved the [borrowing design](../design/borrowed-lookup.md): one native `Borrow` refinement, separate `BorrowEquiv`/`BorrowHash`/`BorrowOrd` laws, designated `PartialEq::equiv` and `EqOf<T>`, and the optional lawful extension. Hash lookup needs the first two compatibility laws; tree lookup derives equivalence from full order compatibility. [Certificate work](borrowed-lookup-certificates.md) starts with core's existing identity implementation, then the recorded inventory. Full normative migration, snapshot support, policy lowering and key stability remain required; fieldwise hashing alone never certifies an arbitrary borrow.
- **Additional certificates.** The initial mechanism derives a sibling certificate from an existing verified contract, using captured inputs, the actual result and existing meta results. Settle its registration syntax and verify non-circular dependency checking. Independently attaching another proof annotation to an existing body remains deferred, as do duplicate runtime bodies.
- **Conditional evidence and lookup.** The owner adopted the [native-validity rule and first milestone](../design/meta-results-and-refinement.md#conditional-evidence-and-native-validity), covering method and implementation conditions including hand-written bodies. Reconcile it into RFCs/rules, validate generic and recursive derives, evidence for complete trait references, comparable and incomparable source-level views, and designated operator views. Monomorphization must not add hidden stronger facts. The required [annotation follow-up](conditional-refinement-annotations.md) is open, with named conditional bindings and a real linked-list hashing loop as acceptance work.
- **Dependent elaboration.** Validate hidden witnesses, named and positional assignment, ancestor projection and implicit exits from `?` or macros. An unsupported exit must be rewritten explicitly, not exempted from a contract.
- **Deferred scope.** General dependent contract subtyping, refinement evidence on trait objects, meta results on logic functions, combined implementation blocks and protocols beyond the existing returned-loan rules remain outside the initial design.

The permission-core issue and the [default-capture reconciliation](model-capture-and-trait-observations.md) remain independent. This reconciliation must not decide pointer identity, change snapshot construction, or choose implicit models merely to make a trait example work.

## Acceptance and rejection workload

Before closing this issue, supply decided litmus examples for each changed rule and identify their authorization. At minimum, cover:

- Named and positional witnesses with dependent proofs; an omitted witness retained under a hidden binding; anonymous direct proofs without recursive extraction from arbitrary logical data.
- Explicit base and refined calls, generic calls under only a base bound, comparable and incomparable unqualified views, and a stronger custom equality refinement whose operator receives only the designated contract.
- Reassignment preserving a mutable proof's proposition template, an old copied proof remaining about old values, an omitted proof destination staying unchanged, and rejection of duplicate destinations or an unrelated proposition.
- Single evaluation and retention of runtime effects before logical meta construction; ordinary Rust drop and unwind behavior during assignment; every normal return, including `?` and macro-generated exits, establishing its selected contract.
- Rejection of exported proof inputs, ordinary results exposing logical data, required public Locus bounds, forged refinement evidence and arbitrary Rust callbacks treated as verified. Include an eligible concrete function whose output-only meta result is erased.
- One native generic implementation with conditionally available evidence; exact identity for trait arguments as well as `Self`; applicable Rust orphan rules; rejection of circular certificates; and derivation of a sibling contract without rerunning the method.
- Hash and borrowed lookup cases only once their integration gates above have been settled. Existing Rust spike results must stay distinguished from checking these programs as Locus.

Run the repository checks and PR guards, and report any compiler or lowering spike separately from design review. Closing this issue requires the actual RFC/specification/example migration, not merely links to the canonical note.

## Log

### 2026-11-28, PR #26 and owner discussion

The owner approved the canonical design after reviewing the meta separator, mutable rebinding, export restrictions, static contract selection and refinement certificates:

> Good - let's consider this settled now. Please commit it, push the PR in background. What other items did we have in the issue list? What's next?

PR #26 publishes the canonical design note and links it from the affected drafts. This issue records the remaining migration and integration work without changing existing rules, decided outcomes or trust entries.

### 2026-11-28, conditional-refinement experiment

The owner requested a spike following Claude's review of native Hash/Hasher
state contracts. The [report](../spikes/conditional-refinement/README.md) and
[open decision](conditional-refinement-validity.md) cover conditional bounds
at method and implementation level, separate proof contexts, call-target
preservation, and the native-validity boundary. This is experimental evidence;
the hashing migration and semantic choices above remain open.

### 2026-11-28, owner adopts conditional native validity

The owner approved option 1 with explicit coverage of hand-written conditional
implementations, anonymous conditional facts in refined result proofs, and
native facts reusable at corresponding program points under normal scope and
framing. The canonical note now records the permanent rule and initial limits.
The required annotation follow-up and its selection decision are open, with a
linked-list traversal example. RFC/spec reconciliation and the independent
hashing contract migration remain outstanding.

### 2026-11-28, owner approves borrowing and canonical equality policies

Recorded the I08b refinement architecture, all-snapshots equality laws, `EqOf`
defaults for ordinary runtime collections, and optional lawful extension in a
linked canonical note. The identity certificate is the first implementation
test. The current named-condition rule already supplies logical branch proofs;
no new `if` rule was required. Actual certificate registration, checked helper
lemmas and RFC/spec migration remain under the linked design issue.

### 2026-11-28, StableSnapshot and model-capture reconciliation

The owner requested committing the approved structural stability property to
PR #27. The canonical note now links its certified-operation bounds and
implementation gates. Separately recorded the mismatch between the later
model-default direction and snapshot-default RFC/specification text; refining
an actual method does not silently choose its model or change its relation.
