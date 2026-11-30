# I20: sealed values across separate Rust crates

## Result

The experiment supports the existing sealed-value boundary. A private
representation, eligible constructors and methods, and whole-value replacement
let ordinary Rust handle proof-bearing values without seeing their proofs.
Their validity can survive a native handoff even when the specific value and
its relationship to the input are no longer known to Locus.

No new language mechanism is indicated by these probes. Rust privacy is only
one part of the argument: Locus must also check the provider's bodies, generated
implementations, exports and boundary metadata. Deliberate bad exports show
that rustc alone does not enforce those requirements. These controls demonstrate
why existing rules are needed; they do not discover a new accepted Locus bug.

The experiment does **not** implement or run Locus erasure, a boundary checker,
the logical frontend or the proof kernel. All executable provider interfaces
were written by hand as proposed export mirrors.

## What ran

With rustc 1.100.0 on x86_64-unknown-linux-gnu:

- Three libraries were independently compiled to rlibs in each build mode:
  sealed_api, native_client and deliberately incorrect bad_exports.
- A fourth, downstream test crate used only those artifacts and their Rust
  metadata. It ran 19 tests in debug and again with optimization: 13 positive
  runtime controls and 6 counterexample tests, all passing in both builds.
- Seven downstream compiler fixtures rejected with the expected diagnostic
  codes: private field read/write, private construction/destructuring, a hidden
  proof-input constructor, mutation of a field read by a parent invariant, and
  attempting a Copy-based Cell read of a non-Copy type.
- The runner passed 19/19 command checks, including the compiler version and
  Rust formatting. These are command checks, not 19 additional proof tests.

Commands and diagnostics are in results/commands.json and results/*.log. The
runner uses no third-party dependencies. `python3 studies/check_layout.py`
checks 10 future crate layouts and 54 declared modules; this is path/module
wiring validation, not compilation of the Locus workloads.

No Miri or sanitizer run was performed. The normal mirror libraries forbid
unsafe code. One deliberately unsafe control in the test crate reconstructs
Small from unrestricted u32 bits under its explicit transparent representation;
it is a Rust-valid but Locus-invariant-invalid value, used only to demonstrate
the already-recorded unsafe-invariant assumption.

## Positive boundary coverage

| Route | Observation from the Rust experiment | What a future Locus check must establish |
|---|---|---|
| try_new / reduced | Native callers obtain a bounded Small through runtime validation or normalization | Constructor proof obligations; correct export of ordinary inputs |
| value accessor | Rust sees `fn(&Small) -> u32`, with no returned proof tuple | Locus metadata retains the output-only meta guarantee |
| Vec / Option | Generic native iteration moves a genuinely non-Copy OwnedSmall | Returned sealed values regain their invariant; no assumed selection/nonempty fact |
| Cell | Copy/get and replacement work for Small; OwnedSmall fails the Copy bound | The Copy/Clone implementations themselves are checked |
| Mutable handoff | Whole-value replacement changes 7 to 23 while preserving the range | Old observations remain historical, not facts about the new value |
| RefCell | Guard reads observe valid replacements | Designated guard/reborrow contracts; no arbitrary Deref during capture |
| Forgotten RefMut | A shared borrow fails, but exclusive get_mut still reaches valid data | Validity cannot rely on a guard destructor having run |
| Mutex poison | Recovery observes the valid replacement installed before panic | Certified mutation establishes validity, not the poison flag |
| Arc / thread | A Small travels through a real thread and a mutex | Only this payload's Send/Sync behavior was exercised; no general concurrency proof |
| Callback / iterator | Native code calls a constructor and a closure capturing sealed Small | Eligible callback projection and capture analysis |
| Associated type / plain dyn | Native Source<Item = Small> returns a valid sealed value | Normalize exposed logical data in actual boundary metadata; this is not a logical-refinement trait object |
| Native unwind | A replacement survives a caught panic and changes the value | No success certificate from the failed call; recover validity under existing rules |
| Public sealed child | An Envelope with no parent relation allows replacing its Small field | A parent relation would require closing that mutation path |

Assertions of exact output values in the Rust tests check runtime behavior only.
They do not grant equivalent Locus contracts to native_client. In particular,
the client workload must match the Option from reverse_pop even though the test
can see that its concrete input is nonempty and its implementation returns one.

## Counterexamples and what they require

### A private proof is not enough when its data is public

bad_exports::PublicField hides the proof marker but exposes value. A downstream
safe assignment changes 7 to 500 while retaining the old marker. The export rule
must close every field the invariant reads, not only proof fields. OrderedPair
tests the same condition when those fields are themselves sealed Small values.
By contrast, Envelope has no relation involving its child, so replacement is fine.

### Erasing a required input changes who can construct values

bad_exports::BadSmall::from_proven_bad accepts every u32 after its hypothetical
proof parameter is dropped. A safe caller supplies 500. The proper mirror makes
the corresponding constructor inaccessible to the native crate, while try_new
remains public and establishes the condition at runtime. This tests the intended
export SHAPE only: no tool here chose that visibility from a Locus declaration.

Likewise, a loose `(u32, Proof)` permits changing the numeric component while
retaining the certificate marker. The tuple must not be treated like a sealed
type simply because its proof occupies no runtime storage. Existing restricted
shared-loan exceptions remain separate and are not exhaustively tested here.

### Native derives are not invariant proofs

A Rust `derive(Default)` on a record with an erased marker produces value 0.
It cannot establish a logical invariant `value > 0`. Locus must verify generated
constructors and trait bodies as it verifies handwritten ones. This does not
mean banning Default: a manual implementation producing 1 would have a valid
proof obligation. The Copy/Clone mirror on Small also does not prove Locus's
derive implementation correct.

### A callback's result contract is not the intermediary's contract

Functions returning 7 and 500 share the same native `FnOnce(u32) -> u32` shape.
Moreover, native ignore_callback can return 500 even when given the bounded
callback. Knowing the callback's specification alone cannot establish a bound
on an uncontracted intermediary's returned u32. A contract connecting the two
is required. Returning sealed Small instead preserves its invariant by type.

The future sources include both controls: an arbitrary plain callback cannot
be promoted to a certified one, and even a truly bounded callback cannot supply
the missing intermediary result relation merely by being passed as an argument.

### Arbitrary unsafe clients need the existing assumption

The mirror's transparent Small consists of a u32 and an inhabited zero-sized
marker. An unsafe transmute can therefore create value 500 without Rust UB in
this representation. Privacy does not stop arbitrary unsafe construction.
The existing `assumed.unsafe.invariants` entry is necessary in addition to Rust
memory safety. No new unsafe allowance, axiomatic certificate or trusted bridge
is added by this experiment.

## Future Locus workload

[studies/sealed-interop](../../studies/sealed-interop/README.md) contains three
independent future crates: a .lc provider, an ordinary .rs intermediary, and a
.lc client. Their manifests encode dependencies; a real driver still needs to
select the Rust export and retain logical metadata. Ordinary Cargo cannot build
this graph today. It is not linked to executable code from this spike.

[PROGRAMS.md](../../studies/sealed-interop/PROGRAMS.md) reproduces every annotated
source. Seven client functions cover vectors, replacement, Cell, RefCell, Mutex,
sealed callback captures and associated results. Ten negative workloads cover
stale observations, loose proofs, public invariant fields, proof-input export,
proof captures, callback contract loss, associated-type exposure, foreign ABI
and unchecked Default. They are intended rejection/proof-failure cases, not
decided litmus or observed checker results. Some may fail at an earlier boundary
than the illustrated obligation; no exact diagnostic is claimed.

## Remaining work and recommendation

I20's runtime/export-shape spike is complete. In the 30 November follow-up, the
owner locked its policy and closed the design discussion. Actual Locus
export/import checking and proof recovery remain open under
[I21](../../issues/mechanical-locus-validation.md). The next useful
validation is a real small end-to-end check, not another mirror of the same
privacy behavior. It must cover:

1. Selection of exported native signatures and checked provider construction.
2. Retention/authentication of logical metadata without exposing proof makers.
3. Cross-crate invariant recovery and loss of unsupported historical facts.
4. Associated-type and callback capture/result exposure, including the two
   different directions of contract forgetting and acquisition.
5. Checked native derives and the existing unsafe-invariant obligation.

The result supports continuing with the current policy; it does not settle
unfinished frontend/lowering details, establish all closure semantics or claim
that Rust's type system represents Locus proofs.
