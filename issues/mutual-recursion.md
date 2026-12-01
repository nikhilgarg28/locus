# Logical recursion through helpers and nested data

- **Kind:** design
- **Status:** open
- **Blocks:** I22 termination elaboration, nested-inductive traversal and the B-tree observer without fuel
- **Rules:** `logic.fn.total`, `logic.types.positive`, `core.conversion`

## Adopted direction

The owner adopted the revised I22 design on 30 November 2026. RFC 0002 decision
131 and `logic.fn.total` record it. Each function supplies its own structural
descent or `#[decreases(...)]` measure. The checker compares **successive
occurrences of that same function on a nested call chain**, not the measures
of two different functions on every edge. Every cycle is covered, including
one in a helper that never returns to the initial function. Sibling calls
after a return are not compared.

Measures are scalar or nonempty lexicographic tuples of Nat/Int components;
repeated occurrences need nonnegative Int components. Functions in a group
may have different tuple lengths and need no cross-function ordering. The
earlier proposal's shared order, equal lengths and per-edge phase requirements
are superseded. The initial supported group form remains entirely structural
or entirely explicitly measured. Mixed elaboration is not adopted.

Branches and ordinary lemmas provide the evidence; no public termination-proof
argument or whole-chain predicate is required. Measures and proofs cannot
depend circularly on the totality they justify. Ordinary runtime recursion and
productive corecursion are separate. Recursive groups remain folded on symbolic
arguments under `core.conversion`.

This settles the policy, not an implementation. The issue remains **open** for
the checking and library-interface gates below. No Locus compiler has checked
the new decided targets, and the owner has not started the compiler build.

## Remaining gates

1. **Checked termination construction.** Compose call-argument relationships
   through helpers and nested cycles, retaining the appropriate invocation
   anchor. Cover all paths, not bounded unrollings or only one selected cycle.
   Size-change analyses or synthesized global rankings may propose evidence;
   the kernel must check the resulting construction. Decide deterministic
   analysis limits without treating unsupported cases as soundness rejections.
2. **Dependency and callback summaries.** Account for resolved trait methods,
   associated definitions, closures and proof terms. Prevent indirect circular
   measures and termination lemmas. An independently total traversal can be
   reused through its callback interface; a normal-return equation alone does
   not justify recursion inside it.
3. **Nested inductives.** Support trees containing Seq<Tree> and mutual
   expression/statement types with checked positivity and induction. Lowering
   nested types to mutually inductive core definitions is a candidate; Rust
   acceptance or an unproved size theorem is not evidence.
4. **Proof-carrying traversal interface.** Provide an ordinary logical helper,
   provisionally `map_members`, or an attach-then-map construction. Callback
   evidence uses membership by `===`. Validate its dependent proof-parameter
   signature, membership transport and structural-descent elaboration. The
   [traversal-interface decision](logical-traversal-interface.md) and open tree
   callback example record the target without fixing that API.
   Automatic rewriting of ordinary map is later work using proved equations.
5. **Proofs and diagnostics.** Expose the earlier/later invocation, intermediate
   path, instantiated measure and unresolved comparison or nonnegativity fact.
   Show the failed tuple component. Do not silently expand ordinary proof-hole
   search. Construct tuple proofs from checked evidence and test lemma repair.

## Acceptance workload

- Direct recursion remains accepted; mutual structural and measured helper
  cycles need no author-written global measure or phase.
- Measured functions in one group use different tuple lengths; a lexicographic
  decrease permits later components to increase, but all required lower bounds
  still hold. Sequential sibling invocations are independent.
- Reject an unchanged/increasing cycle and an internal nondecreasing helper
  cycle, even when returns to the original function would decrease.
- Reject circular measures through helpers and circular proof dependencies;
  reject mixed structural/measured groups in the first supported form.
- Check nested tree size and a proof-carrying child traversal. Reject a callback
  that recursively calls on the original parent.
- Replace the stdlib study's fuel/worklist B-tree observer and prove its laws.
  Keep its existing source as historical evidence until that rewrite is checked.
- Test literal unfolding versus symbolic folding for mutual groups. Retain
  ordinary runtime recursion without measures.

The actual proof replay belongs with [I21](mechanical-locus-validation.md).
Source examples and repository metadata checks are not mechanical validation.

## Log

### 2026-10-26, opened on GitHub as #16

Moved into the repository from [GitHub issue #16](https://github.com/nikhilgarg28/locus/issues/16) on 2026-10-27. The text above is the issue's as it was then.

### 2026-10-27, PR #10

Now cites the spec rules it is about, which RFCs 0001 and 0002 add, so that `cargo xtask context` and the site show it beside them.

### 2026-11-30, owner adopts I22 with same-function descent

The owner asked:

> When going from f -> g -> f as part of recursion chain, couldn' we require that measure for any two successive f calls is decreasing (vs measure decreasing from f -> g).

After the revised proposal explained coverage of every cycle, local measures,
proof-carrying helpers and kernel-checked construction, the owner said:

> Sounds good - let's do it

Recorded RFC 0002 decision 131, revised `logic.fn.total` and recursive conversion,
and added acceptance/rejection targets. The old infinite ping/pong example stays
rejected with a non-descent diagnostic instead of the former blanket ban.
Moved this issue from later to open for the enumerated implementation gates;
no compiler, kernel, automatic traversal rewrite or runtime termination feature
has been implemented or newly trusted.
