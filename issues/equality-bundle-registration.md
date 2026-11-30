# Registering equality bundles across fundamental wrappers

- **Kind:** design
- **Status:** open
- **Blocks:** I17's generic Rc/Arc comparison certificates and equality-bundle metadata

## Scope

[I17](shared-ownership-rc-arc.md) exposed a std specialization path: Rc/Arc may
short-circuit comparison of identical allocations when the payload has native
Eq. A native Eq implementation is not a checked reflexivity proof. A truthful
per-method reading is therefore weaker than the certified PartialEq<Self>
bundle that generic library certificates need. Heterogeneous PartialEq<Rhs>
does not acquire this extra policy merely by sharing the trait name.

The adopted policy is to check a candidate's own comparison and native Eq on
its fundamental wrappers wherever that candidate bundle applies. Independent
method readings remain available when the bundle is withheld. Native Rust
implementations remain valid programs. The [registration spike](../spikes/equality-bundles/REPORT.md)
tests this direction; it does not implement the complete certificate checker.

## Registration obligations

- Derive fundamental constructor information and implementation identities from
  the supported toolchain and checked crate metadata. Do not hard-code a list
  as language semantics, or assume core/alloc will not add implementations.
- For each relevant native Eq implementation, nested wrappers included, prove
  the laws under the candidate's recorded prerequisites together with the native
  implementation's conditions. Do not assume certified parameter bundles that
  those prerequisites do not supply.
- Check the exact method reading and native implementation identity. Ensure
  registrations cannot justify themselves through a cycle. Import law evidence,
  not public Rust marker impls or a runtime method that could panic/diverge.
- Apply the same procedure to designated foreign/library certificates.
- Preserve generic implications at every instantiation. Never publish a blanket
  certificate then withdraw one concrete instance during monomorphization.
- Cover every specialization path a generic library contract may encounter.
  Other paths can be justified by Rust's enforced semantics, a trusted unsafe
  trait contract, checked laws, or a common postcondition; this equality policy
  does not automatically apply to every optimization marker.

## Family-wide cost and diagnostics

One uncertified `impl Eq for Box<Local<u8>>` can withhold the blanket bundle for
`Local<T>`. A family bound must cover that overlapping instantiation, and Rust
usually offers no bound meaning "every T except u8". A separate justified
certificate for `Local<u16>` can still exist.

The diagnostic must name the responsible native impl, its wrapper path, the
candidate family and overlap conditions, and the missing or failed law. Offer
removing that Eq impl, making the comparison reflexive and certifying Eq, or
publishing separately justified instantiations. Do not imply the native Rust
code is ill typed or that its independent method reading is false.

## Ordered implementation validation

The finite model is not closure over actual rustc metadata. Its unsupported
bare-root blanket case is the first integration target, not a peripheral
limitation. Standard/library certificates go through the same registration
checks as user certificates, with no bypass. Validate in this order:

1. **Standard blankets from actual rustc metadata.** Start with Box, references,
   Option, Vec and tuples, then Rc/Arc. Box<T> and &T exercise fundamental
   stripping to a bare parameter; Option<T>, Vec<T> and tuples also exercise
   nominal/multiple-parameter matching. Prove obligations under the candidate's
   recorded parameter bundles together with each native impl's conditions,
   following the Wrapper<T> reasoning. Include coexisting downstream impls on
   fundamental wrappers and their exact applicability conditions. For example,
   core's `impl<A: Eq> Eq for &A` does not supply Eq for &Local when Local lacks
   native Eq; a legal downstream `impl Eq for &Local` is a separate case to
   cover. Do not confuse overlapping candidate families with impls rustc would
   reject as incoherent. Recover the supported toolchain's complete native
   conditions rather than assuming all containers have the same bounds.
2. **Downstream implementation metadata.** Extract the downstream Box<Local>,
   reference, nested-wrapper and Local<T>/Box<Local<u8>> implementations from
   compiler metadata rather than the spike's hand-authored fixtures. Test a real
   upstream generic certificate with downstream instantiation. Include aliases,
   associated types, lifetimes/consts and dependency/toolchain changes in the
   normalization/import work. Fingerprinting alone is not authentication.
3. **Kernel-checked law evidence.** Once the certificate encoding exists, check
   the actual logical proofs under the exact recorded prerequisites and matched
   native conditions. Reject forged markers, hidden assumptions and circular
   registration. Verify that refined and native elaboration select the same
   runtime implementation. Earlier metadata tests must not be described as law
   verification or treated as certificates that can already be published.

## Retained acceptance tests

Retain the spike's tests: Bad, f64, Wrapper<T>, conditional derives, native Eq
without certification, downstream Box<Local>, &Local, &mut Local, nested Box,
Pin<Box<Local>>, and Local<T> with Box<Local<u8>>. Include imported blanket
lifting, absent parameter evidence, cyclic evidence, library/foreign metadata,
and toolchain changes. Registration of an entire native generic family must
succeed or fail before downstream instantiation, not at link-time proof search.

## Log

### 2026-11-29, I17 review and focused registration spike

The owner asked whether this mechanism needed a spike and supplied the reviewed
family-wide policy and nine-case matrix. Real Rust probes reproduce the wrapper
specialization hazard, the family-specific case and the failure of naive marker
encodings. A separate finite registration model checks explicit obligations,
prerequisites and dependency cycles. Keep the implementation gate open: actual
metadata extraction, full trait solving and kernel-checked certificates have
not been demonstrated. No spec expectation or trusted entry changes here.

### 2026-11-29, policy adopted; std blankets are the first integration gate

The owner agreed with the spike's conclusion and supplied the follow-up review
prioritizing standard generic implementations. Keep the policy settled and the
checker open. The next validation uses real std metadata first, then extracted
downstream metadata, then kernel law checking once an encoding exists. This
orders implementation work; it does not request another finite policy spike or
claim that the present model accepts bare-variable blankets.
