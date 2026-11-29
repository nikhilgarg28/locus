# Shape/content follow-up: results and recommendation

Prepared 2026-11-29, extending the first destructor spike at `f7bf5ed` on PR 31.
The owner authorized the corrected split and its adversarial tests with “Go for
it.” This is an exploratory workload, not an accepted memory specification.

## Judgment

The shape/content separation works as a direction: base destruction does not
need Snapshot, and the tested native owner handles non-observable elements.
However, **the proposed generic global `stored<T>` plus write certificate is
inconsistent for higher-order logical contents**, even with fresh stamps,
Maybe-valued lookup and StableSnapshot. Do not designate it for every T.

A payload can hold a stable pure logical function `f: Version -> Nat`. Define
`diagonal(v)` to return 0 if stored<Payload>(v) is None, and otherwise return
`stored_payload.f(v) + 1`. The definition contains no syntactic recursion.
Write Payload{f:diagonal}. At the fresh returned version k, the content contract
then establishes:

```text
stored<Payload>(k) = Some(Payload{f:diagonal})
diagonal(k) = diagonal(k) + 1
```

Natural arithmetic gives False. This is not the early-final-value attack: no
mutable loan or early future stamp is used. The function was defined at every
Version. Nor does this require function extensionality. The bridge's generic
recording guarantee, not the user's function type, breaks the totality model.
See [the annotated counterexample](locus/content-cases/higher_order_diagonal.lc).

The new diagnostic model reproduces recursive evaluation if it accepts this
recording. That runtime mirror is impure and its RecursionError is not a kernel
proof; the immutable logical equations above are the soundness argument. Locus
elaboration and kernel checking of the complete source are not available.

This extension therefore supports the base API and the first-order u32 workload,
while **refuting the unrestricted generic content interpretation**. The source
keeps that interpretation clearly marked as the rejected candidate under test.
No accepted rule or trust entry is changed.

## Tested candidate API, in ordinary terms

| Layer | Description | Bound needed on element T |
|---|---|---|
| Base shape | Allocation generation/provenance/layout/type binding, initialized slots, access authority | None beyond the native sized-T interface |
| Slot label | Uninit or Init(version); fresh version on writes and completed mutable loans | None |
| Historical content | `stored<T>(version) -> Maybe<Snap<T>>` | StableSnapshot |
| Readiness | Each initialized stamp has Some(s) with T::valid(s) | StableSnapshot plus actual physical correspondence |
| Content observer | Decode the prefix's versions into Seq<Snap<T>> | Readiness and shape proofs |
| Model | An abstraction of the observation | Separate Model contract; not needed to destroy anything |

The allocation's pointer and layout remain runtime data. Versions, descriptions
and proofs erase. Allocation<T>'s designated capture observes its pointer and
metadata, never T, so an owner's shape can be captured without capturing its
elements. This is a proposed bridge capture recipe, not permission for users to
implement Snapshot. Its concrete lowering remains unimplemented.

In the first-order candidate, the owner stores no second contents sequence.
`elements` is computed from slot labels under a readiness proof. The sample conditional observer obtains that
proof from `certify_contents`, a proposed read-only certificate of the same
physical correspondence invariant. It can apply to an owner created through the
base interface. Its proof/runtime body erases; it does not walk memory at runtime.
Its justification still must be proved or explicitly designated with the bridge.

For that restricted workload this avoids conditional proof-field storage for the
minimal owner/observer. The generic higher-order counterexample prevents treating
this as a universal solution to the storage gate.
It does NOT solve every need for conditional storage elsewhere, nor construct a
total pure Model of arbitrary hypothetical owner snapshots. The latter cannot
call a runtime certifier or assume every fabricated Init(v) has contents.

The candidate ContentOps trait refines MemoryOps, certifying the same primitive
implementation. It adds postconditions without adding a resource precondition.
The concrete u32 round-trip client consumes those certificates. The Rust compile
fixture checks an unbounded owner plus a conditional observer; it is not a test
of Locus's refinement elaborator. Implementation-level certificate spelling and
generic refined loop annotations are still the existing gates.

## What the tests establish

| Check | Current result |
|---|---|
| Rust debug / release | 30 tests passed in each |
| Miri default / explicit Tree Borrows | 30 tests passed in each |
| Rust compile fixtures | 23 expected outcomes: 7 accept, 16 reject |
| Existing subprocess probes | 4 expected outcomes |
| Shape/content diagnostic scenarios | 6 passed |
| Bounded content histories | 2,401 traces, 4,770 successful transitions |
| Adversarial controls | 4, including the higher-order totality failure |
| Pending-term abstract IR | 6 expected outcomes: 3 permitted, 3 rejected |
| Prior terminal-phase abstract IR | 18 expected outcomes |
| Prior resource/cleanup finite models | 667 transition assertions; 364 traces |
| New target Locus fixtures | 9 annotated, not compiled |

The actual Rust tests construct a closure capturing a destructor-bearing value,
store it in Buffer, invoke it and destroy it. The captured value is dropped once
and the buffer allocation is released. An unbounded native helper is instantiated
with both a closure and u32. A foreign Mutex value and a zero-length buffer of an
empty enum are also destroyed without any observation trait bound.

The Rust Option<Empty> encoding compiles. A purported total function returning
Empty with no input evidence fails with E0004. Calling a content observer on an
unobserved closure fails with E0277. A Snapshot-bound Drop still fails E0367,
confirming why the base-contract split is necessary.

The content model checks actual value/record agreement after each modeled
successful write/take/mutable-loan transition and keeps every historical equation
unchanged. It models protected authority separately from client descriptions.
It rejects forged stamp changes, fabricated uninitialization, freeing live or
borrowed storage, cross-instance access and stale authority after address reuse.
A same-type mutable loan changes only its slot's version on completion; unrelated
versions remain fixed. The first interface suspends the WHOLE permission while
the loan lives, so it does not claim simultaneous disjoint loans are solved.

The model uses a runtime table for diagnostics. This is not proposed executable
Locus storage. Its type labels are diagnostic strings, not Rust TypeId; the proposed API must
not acquire a T:'static bound (a borrowed-element encoding also compiles).
It checks compatibility with the actual protected frame; it does
not prove frame preservation for every possible frame or enforce all Rust
aliasing/linearity rules. The existing Rust and algebra checks cover different
parts of that boundary; their conjunction is not a soundness theorem.

## Necessary conditions, insufficient for higher-order contents

### Optional contents, including empty and wrong types

A Version is not evidence that a T exists. `stored<T>` returns Maybe rather than
Snap<T>. Only a matched recorded value justifies Some(s); arbitrary or wrongly
typed stamps do not justify extraction. Decode's None branch must eliminate a
contradiction from an existence proof, never invent a default T snapshot.

The diagnostic model returns None for an already-issued stamp associated with
a different type, and it has no records producing an empty-type snapshot. These
are tests of one conservative interpretation; the public contracts need only
promise the established Some equations and their validity, not a complete
classification of every stamp.

### No early access to mutable-loan results

A replacement stamp occurs in the parent's final description, not as an ordinary
meta-result witness returned at acquisition. Applying `version` or `stored` does
not erase the pending-final dependency. It remains legal inside proofs and
illegal as independent logical data until completion. Reborrows delay completion;
parent current observations are unavailable while the original loan lives.

The abstract IR checks direct terms, helper/alias propagation, proof contexts,
completed current observations and old historical observations. It is manually
specified IR, not a parser/dataflow implementation for the .lc files.

An early stamp API could expose a ghost Nat's final value and let the program
assign that Nat to its predicted final value plus one. The negative control
checks nonexistence of a fixed point over a bounded range; the mathematical
contradiction is n = n+1 over Nat. It is not a kernel-checked proof here.

Restoration during unwinding or forgotten references is a logical loan-completion
obligation. It cannot depend on a Rust guard's destructor running. This extension
models explicit completion only; the prior destruction tests do not prove this
restoration rule for all Rust control flow.

### Protected authority and immutable historical interpretation

Client generic resource updates must be compatible with protected authoritative
state. They cannot replace the version for actual bytes 3 with a stamp recording
7, or clear a live slot to justify free. Generic create produces another instance;
it cannot attach a fresh abstract token to an existing allocation. Full resource
algebra construction and the correspondence proof remain open.

Freshness must cover creation history, including retirement; ordinary mint is
not sufficient. Old snapshots may survive freeing and address reuse without
resurrecting access. Abandonment can still leak memory, so token emptiness is not
a deallocation receipt.

A subtle additional constraint: `stored` is one immutable logical function.
An unissued version must NOT be known to map to None and later map to Some. The
model's `Unknown` is epistemic lack of an equation, NOT a third Maybe constructor.
Its growing table records established equations, not mutations to the logical
function. The trusted/mechanized interpretation must justify that all equations
can coexist and cannot reveal future content through existing observable names.
The test table alone does not construct that interpretation. In fact, the
higher-order diagonal proves that the unrestricted proposed interpretation
cannot satisfy all the claimed write certificates.

## One-word Owned and niche

Owned<T> now stores NonNull<T>, ownership PhantomData<T> and its ZST permission.
Capacity 1 is implicit; destruction builds a temporary descriptor for the existing
private bridge. On this target, Owned<u32>, Option<Owned<u32>>, Owned<Zst> and
Option<Owned<Zst>> are each one machine word. Buffer<u32> remains three words.

All earlier pinning/panic/consuming-extraction tests passed after this change.
An over-aligned single owner retains its original deallocation layout, and a
borrowed pointee cannot escape its source lifetime. These measurements apply to
sized T and the default allocator on the tested toolchain, not to DSTs, custom
allocators or a stable Rust ABI promise.

## Remaining gates and recommendation

Keep the unconditional base ownership/initialization/destruction layer. Keep
non-Copy ZST tokens and the tested combined cleanup path. **Do not adopt the
generic global historical lookup interface in this form.**

The best next direction is explicit frozen, typed content observations, with
shape available independently for all T. Their type dependencies must be visible
to normal positivity and termination checking. A logical function may close over
an earlier frozen observation, but there is no universal pure lookup into future
content. This may bring back conditional content storage/certificates; that is
preferable to hiding the problem in an inconsistent global accessor.

A universal opaque World argument alone is not a repair: a payload function can
be diagonal over World and Version together. Typed stamps with suitable dependency
restrictions are another candidate worth evaluating, not an established fix.
An interim first-order observation restriction could support u32-like content,
but must be specified precisely; StableSnapshot by itself does not express it.

Remaining work:

1. Choose a content representation that blocks the diagonal while supporting
   ordinary first-order elements and higher-order ghost values where possible.
2. Prove protected authority/physical correspondence, including type/lifetime
   indexing and generativity, for that representation.
3. Implement descriptor capture/lowering for all native T and registration of
   conditional certificates without rescuing native resource obligations.
4. Establish loan-end restoration through unwind, reborrows, reference replacement
   and forgotten handles, without exposing future data or relying on Drop guards.
5. Settle readiness/public Model signatures and conditional storage as needed,
   then elaborate and kernel-check the Locus workloads.

No normative rules, decided litmus outcomes or active trust entries change.
The issue records stay open. The higher-order counterexample is the most important
new finding; the successful finite first-order tests do not override it.
