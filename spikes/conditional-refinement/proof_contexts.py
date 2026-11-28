#!/usr/bin/env python3
"""Small explicit VC model, NOT a Locus parser, verifier, or proof kernel."""
import json
from pathlib import Path
import z3 as z

OUT = Path(__file__).resolve().parent / "results"
(OUT / "vcs").mkdir(parents=True, exist_ok=True)
records = []


def query(name, assumptions, goal, expected, context, note):
    solver = z.Solver()
    solver.set(timeout=10000)
    solver.add(*assumptions, z.Not(goal))
    status = str(solver.check())
    (OUT / "vcs" / f"{name}.smt2").write_text(solver.to_smt2())
    result = {"name": name, "context": context, "expected": expected,
              "actual": status, "passed": status == expected, "note": note,
              "goal": str(goal), "assumptions": list(map(str, assumptions))}
    # Direct assumption reuse is useful for illustration, not independent
    # evidence that a compiler establishes or transports that assumption.
    direct = any(z.is_true(z.simplify(a == goal)) for a in assumptions)
    result["evidence_kind"] = (
        "direct-assumption illustration" if direct else
        "event-order countermodel" if name == "reject_wrong_event_order" else
        "hand-written formula check")
    if status == "sat":
        result["countermodel"] = str(solver.model())
    records.append(result)
    print(f"{name}: {status} ({'PASS' if result['passed'] else 'FAIL'})")


# Program values are SSA names. Native u32 validity is available in BOTH views.
n = z.Int("source_result")
native = [n >= 0, n < 2**32]
conditional = [n < 4]
query("relay_native_no_small_fact", native, n < 4, "sat", "native",
      "Native interface does not certify an ordinary source.")
query("relay_refined_result", native + conditional, n < 4, "unsat", "refined",
      "Additional call fact discharges only the optional result.")

# Runtime obligations always use the native context; even a successful strong
# proof below cannot rehabilitate a failed native obligation.
for operation in ["sealed_construction", "proof_precondition", "unchecked_index"]:
    query(f"reject_{operation}_native", native, n < 4, "sat", "native-runtime",
          "Must reject weaker exposure even if the refined view proves this.")
    query(f"{operation}_strong_would_prove", native + conditional, n < 4, "unsat", "refined-only",
          "Diagnostic counterpoint, NOT authorization for runtime use.")
query("reject_conditional_unreachable", native + [n >= 4], z.BoolVal(False), "sat", "native-runtime",
      "The native branch can execute.")
query("conditional_unreachable_strong", native + conditional + [n >= 4], z.BoolVal(False), "unsat", "refined-only",
      "Only the refined branch is impossible.")
query("guarded_sealed_construction", native + [n < 4], n < 4, "unsat", "native-runtime",
      "A real runtime guard supplies native-valid evidence.")

m = z.Int("unconditional_helper_result")
query("unconditional_helper_retained", native + [m >= 0, m < 4], m < 4, "unsat", "native-runtime",
      "An unconditional verified helper's contract remains available.")
query("ancestor_contract_not_from_child", native, n > 0, "sat", "ancestor",
      "A parent's promise needs proof under its own assumptions.")
query("child_contract_positive", native + [n > 0, n < 4], n > 0, "unsat", "child",
      "Cannot project this promise to an ancestor for arbitrary Source.")
query("reject_forged_marker_certificate", [n == 500], n < 4, "sat", "implementation-certificate",
      "The public Rust marker compiles, but its claimed contract is false.")

# Abstract state and event interpreters are uninterpreted. No concrete hasher
# behavior is assumed. These are finite contract instances, not trait evidence.
State = z.DeclareSort("State")
Event = z.DeclareSort("Event")
step = z.Function("step", State, Event, State)
s0, s1, s2, unknown, recovered = z.Consts("s0 s1 s2 unknown recovered", State)
e1, e2 = z.Consts("e1 e2", Event)
calls = [s1 == step(s0, e1), s2 == step(s1, e2)]
query("hash_native_no_effect_fact", [], s2 == step(step(s0, e1), e2), "sat", "native",
      "A native Hasher bound has no model transition contract.")
query("hash_two_write_composition", calls, s2 == step(step(s0, e1), e2), "unsat", "refined",
      "Expanded run on two events matches successive normal-return contracts.")
query("reject_wrong_event_order", calls, s2 == step(step(s0, e2), e1), "sat", "refined",
      "A commutative concrete hasher would hide this mistake; generic step does not.")

Trace = z.DeclareSort("Trace")
run = z.Function("run", State, Trace, State)
concat = z.Function("concat", Trace, Trace, Trace)
empty, prefix, child = z.Consts("empty prefix child", Trace)
query("loop_without_refined_invariant", [], s2 == run(s0, prefix), "sat", "refined",
      "Return-only mode loses the state/prefix relationship at the loop join.")
query("future_loop_initialization", [run(s0, empty) == s0], s0 == run(s0, empty), "unsat", "future-refined-loop",
      "Uses the empty-trace defining equation.")
query("future_loop_preservation",
      [s1 == run(s0, prefix), s2 == run(s1, child),
       run(s0, concat(prefix, child)) == run(run(s0, prefix), child)],
      s2 == run(s0, concat(prefix, child)), "unsat", "future-refined-loop",
      "Assumes the explicit concat lemma instance; this query does not prove that lemma.")
query("future_loop_exit", [s2 == run(s0, prefix)], s2 == run(s0, prefix), "unsat", "future-refined-loop",
      "A preserved refinement-only invariant supplies the result.")
i, length = z.Ints("index length")
query("reject_refined_loop_runtime_dependency", [i >= 0, length > 0], i < length, "sat", "native-runtime",
      "Native context deliberately lacks the refined invariant; compare the paired refined query.")
query("refined_loop_index_fact", [i >= 0, length > 0, i < length], i < length, "unsat", "refined-only",
      "The optional invariant supplies the same goal only in this context; this pair does not test a compiler's isolation of contexts.")

ta, tb = z.Consts("trace_a trace_b", Trace)
sa, sb = z.Consts("start_a start_b", State)
finish = z.Function("finish", State, z.IntSort())
digest_goal = finish(run(sa, ta)) == finish(run(sb, tb))
query("equal_hashes_complete_premises", [ta == tb, sa == sb], digest_goal, "unsat", "library-law",
      "Equivalence supplies trace equality; builder correspondence supplies initial-state equality.")
query("missing_builder_state", [ta == tb], digest_goal, "sat", "library-law",
      "Different seeds may give different digests for the same key.")
query("missing_equiv_hash", [sa == sb], digest_goal, "sat", "library-law",
      "Runtime equality alone does not equate specified traces.")
query("unwind_no_success_relation", [], unknown == step(s0, e1), "sat", "exceptional-state-model",
      "No successful-call equation is supplied on unwind.")
query("future_recapture_then_success", [recovered == step(unknown, e2)], recovered == step(unknown, e2),
      "unsat", "exceptional-state-model",
      "Conditional on valid recapture by a future catch contract; proves no catch rule.")

# Policy illustrations over explicit obligations, not a context-separation test.
# Routing obligations to contexts is encoded here, NOT discovered or verified.
by_name = {r["name"]: r for r in records}
programs = []
def program(name, runtime, meta, expected, diagnostic="", invariant_mode=False):
    failed_runtime = [q for q in runtime if by_name[q]["actual"] != "unsat"]
    failed_meta = [q for q in meta if by_name[q]["actual"] != "unsat"]
    verdict = "reject" if failed_runtime or failed_meta else "accept"
    programs.append({"name": name, "runtime_obligations": runtime,
                     "meta_obligations": meta, "verdict": verdict, "expected": expected,
                     "passed": verdict == expected, "diagnostic": diagnostic,
                     "mode": "future-refined-invariant" if invariant_mode else "result-only"})

program("Relay", [], ["relay_refined_result"], "accept")
program("Key", [], ["hash_two_write_composition"], "accept")
program("wrong_key_trace", [], ["reject_wrong_event_order"], "reject", "specified event order is not established")
for operation in ["sealed_construction", "proof_precondition", "unchecked_index"]:
    program(operation, [f"reject_{operation}_native"], [f"{operation}_strong_would_prove"],
            "reject", "conditional evidence cannot discharge a native runtime obligation")
program("unreachable", ["reject_conditional_unreachable"], ["conditional_unreachable_strong"], "reject")
program("guarded_sealed", ["guarded_sealed_construction"], [], "accept")
program("unconditional_helper", ["unconditional_helper_retained"], [], "accept")
program("ancestor", ["ancestor_contract_not_from_child"], ["child_contract_positive"], "reject")
program("loop_result_only", [], ["loop_without_refined_invariant"], "reject",
        "missing refinement-only invariant linking state to the processed prefix")
program("loop_future_annotation", [], ["future_loop_initialization", "future_loop_preservation", "future_loop_exit"],
        "accept", invariant_mode=True)
program("loop_runtime_dependency", ["reject_refined_loop_runtime_dependency"], ["refined_loop_index_fact"],
        "reject", invariant_mode=True)
program("forged_marker", [], ["reject_forged_marker_certificate"], "reject")
(OUT / "program-verdicts.json").write_text(json.dumps(programs, indent=2) + "\n")

failures = [r for r in records + programs if not r["passed"]]
(OUT / "proof-contexts.json").write_text(json.dumps({"solver": z.get_version_string(),
    "queries": records, "failures": len(failures)}, indent=2) + "\n")
print(f"PROOF CONTEXT QUERIES: {len(records)} matched, {len(failures)} failures")
raise SystemExit(bool(failures))
