# Explicit typed content: spike report

Prepared 2026-11-29, baseline `8f55561` on PR 31. The owner approved the minimal
base layer, explicit typed contents and the joint trust-review requirement, then
asked to proceed. RFC 0009 records that architecture and remains proposed.

## Judgment

The tested representation supports an owner whose native declaration and Drop
have no Snapshot/Model bound, with a nominal zero-sized content carrier that
normalizes to typed logical contents only when observation evidence is present.
Functions can capture earlier frozen observations, including an earlier
observation of the same payload family, without a global name-to-content lookup.

This is enough to continue with the chosen architecture. It is not proof of
physical correspondence, positivity of all snapshot families or an implemented
Locus conditional-storage mechanism. The candidate observer still has a proof
hole for its conditional correspondence invariant. No active trust entry changes.

The important implementation requirement is now specific: **logical checking
must expand deferred carriers, aliases and associated types before checking
strict positivity.** Rust accepts negative logical dependencies hidden behind
function arguments and nominal markers. It cannot supply that logical check.

## What was built

- A separate Rust crate under this directory, depending only on the earlier
  destructor spike. It reuses that tested native Buffer; it does not add unsafe
  memory code or another allocator implementation.
- A bound-free ContentToken<T> with an identity marker and DeferredContents<T>
  marker. Both are zero-sized. The token is not Copy or Clone.
- Conditional read/write stubs normalizing to `Slots<T::Snapshot>` under the
  stand-in observation trait. They prove type compatibility only, not values.
- An unbounded Owner<T> and unconditional Drop, plus conditional observation
  methods. Native push/pop/get_mut use the same bodies for observable and
  non-observable types; these Rust bodies do not verify Locus resource obligations.
- Explicit frozen-value and operation models, plus a strict-positivity diagnostic
  over hand-authored type expressions and metadata.
- Annotated target Locus modules for storage, base/conditional bridge contracts,
  owner destruction, and a function with a saved observation; nine boundary
  fixtures. [PROGRAMS.md](PROGRAMS.md) includes them all.

There are no fresh per-write version stamps and no global content accessor in
this experiment. Allocation identity still binds authority to storage. A frozen
observation is ordinary logical data, not a token or a source of authority.

## Results

| Check | Result |
|---|---|
| Rust unit tests, debug / release | 8 passed in each |
| Miri default / explicit Tree Borrows | 8 passed in each |
| Rust compile fixtures | 16 expected outcomes: 9 accept, 7 reject |
| Frozen-data scenarios | 5 passed |
| Bounded operation histories | 343 histories, 540 successful transitions |
| Strict-positivity diagnostic | 14 cases: 4 accepted, 10 rejected |
| Pending-data diagnostic | 3 cases: 2 accepted, 1 rejected |
| Locus source compilation / kernel checking | Not available; not performed |

The compile harness initially failed with E0463 because it omitted a transitive
artifact search directory. Adding a guessed `deps` directory was insufficient
on this Cargo layout. It now discovers search directories from Cargo's artifact
messages; all fixtures were rerun successfully. This was a harness correction,
not a type-system failure. The Rust tests also emit one harmless redundant-
semicolon warning in the local empty-enum test; no warning is hidden as a pass.

The prior combined-cleanup panic/pinning tests were not broadened or rerun:
their Rust implementation is unchanged. The new Miri runs execute the additional
carrier/owner paths. No concurrency, DST or custom-allocator claims follow.
The fresh review also found that the original new Miri logs omitted their command
and flags. Both configurations were rerun through `validation/run_miri.py`; the
committed logs and metadata now include toolchain versions and relevant flags.

## Bound-free storage and conditional access

The Rust representation does not put an associated projection in the field's
runtime type. It stores Ghost<DeferredContents<T>>, then exposes a read/write
stub under the observation bound. The source Locus field remains ordinary typed
logical data such as `Seq<Slot<Snap<T>>>`; DeferredContents is a lowering detail.

The fixtures check:

- constructing/dropping an owner of a closure with no observation bound;
- reading the carrier's identity independently of observing its contents;
- conditional read/write normalization for u32 and a u8 alias;
- rejection of a u8 observation used as a u32 observation;
- a frozen observation type that erases a borrowed pointee's lifetime, while the
  native owner still cannot escape that pointee's lifetime;
- rejection of a whole-owner capture while its element reference is live;
- rejection of token copying and access to the private token constructor;
- Rust's continued rejection of adding a bound only to Drop (E0367).

The public Rust Observe trait and Ghost stubs are deliberately not authentic
Locus evidence. A Rust implementation of that trait can be forged. Certificate
registration, the ghost-value checks and the physical correspondence proof must
supply the semantics. Rust compilation does not close those gates.

ContentToken<T> is a representation candidate, not an additional generic resource
primitive. A real bridge needs to tie its instance and typed state to the base
permission and actual allocation. Matching identity and initialization shape are
necessary but do not prove that an arbitrary sequence describes the bytes.
Private fields alone do not fix this inside the defining crate. The new
`forge_current_content.open.lc` shows a runtime function fabricating such a
record. The illustrative Locus struct currently permits that construction;
the required rejection is an open gate, not a tested success. The bridge schemas
must not become callable until construction and mutation are authenticated.
The model rejects both a foreign observation and an old observation offered as
current content, even when its shape agrees.

## Higher-order content that remains useful

The positive workload is an ordinary logical function over an explicit saved
sequence:

```text
reader(saved)(i) = if i < length(saved) then saved[i] + 1 else 0
```

After the live owner changes its first element from 4 to 100, the function still
returns 5 at index zero. It keeps doing so after that owner is destroyed. The
snapshot is a frozen value; it does not retain physical access or a runtime loan.

A second model builds ten functions in the same payload family. Each captures
the preceding frozen sequence of functions and adds one to a saved function's
result. The saved results remain 3 through 13. The environments form a finite
chain of earlier values, with no global accessor or cyclic value construction.
This demonstrates a useful higher-order pattern, not a proof covering arbitrary
logical closures, propositions, maps or recursive types.

## Positivity is not Rust variance

The diagnostic expands Self through sequences, slots, aliases, one supplied
associated-type projection and a deferred snapshot family. It rejects Self
anywhere inside a logical function's argument. In particular, double negative
occurrence is still not strictly positive; ordinary net covariance is insufficient.

Rust accepts both `struct Bad { f: fn(Vec<Bad>) -> u32 }` and an analogous shape
whose argument is Deferred<Bad>. These are valid runtime types; their ordinary
Rust use remains valid. Locus must reject an invalid recursive logical snapshot
capability rather than use rustc's acceptance as a positivity certificate.

The logical checker must use the expanded logical type, including metadata from
other crates. If an associated family cannot be normalized or lacks adequate
positivity information, it cannot simply certify the snapshot. This diagnostic
uses manually supplied metadata; it does not implement that compiler analysis.

The fresh review found that the diagnostic initially skipped metadata validation
inside function domains. It accepted an unresolved family there while rejecting
the same family elsewhere. It now validates the entire expanded type before
checking positivity; four added negative cases cover direct and nested domains,
unknown constructors and unresolved names. This was a diagnostic defect, not a
demonstrated bug in a Locus implementation.

## Remaining obligations made concrete

1. **Conditional correspondence invariant.** The typed carrier alone does not
   prove `erases_to(contents, initialization)` or agreement with bytes. The
   candidate observe method leaves this as an explicit proof hole. The source
   form for conditional invariant storage/elaboration and protection against
   construction inside the defining module remain open.
2. **Native validity.** All physical calls must meet their base resource
   preconditions under native assumptions. A stronger content certificate cannot
   rescue one. The spike tests the encoding, not a Locus proof of the Drop body.
3. **Partial final capture.** Base contracts preserve a ContentToken<T>'s instance
   field while its contents need an unavailable bound. Observing
   `snap!(final!(c).instance)` must not demand a whole-token snapshot. A Rust stub
   can express the result type without the bound; source/core elaboration still
   needs implementation and tests.
4. **Loan-end restoration.** Typed contents are pending while a mutable element
   loan lives. A final relation stays in proofs, and restoration must follow the
   original loan through reborrows, unwind and forgotten references without
   relying on a guard destructor. The model uses explicit completion only.
5. **Generic internal annotations.** A generic push/loop maintaining conditional
   content fields needs the already-open refinement-only annotation work. The
   first milestone permits conditional meta results, not arbitrary conditional
   local bindings or loop invariants. No new syntax is adopted here.
6. **Pure total observers.** Hypothetical content snapshots can contain arbitrary
   slots. Public Model/observer functions still need an explicit validity policy.
   A live runtime certificate is not callable from a pure logical function.

The minimal base layer and explicit typed-content direction are recorded in
RFC 0009. The general global-lookup proposal remains refuted. The review checklist
now asks for a joint consistency argument and includes the diagonal, rather than
assuming that fresh names or individually plausible contracts establish safety.
