#!/usr/bin/env python3
"""Offline Rust, MIR and explicit proof-context probes. No Locus compilation."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
TARGET = ROOT / "target"
OUT = ROOT / "results"
TARGET.mkdir(exist_ok=True)
OUT.mkdir(exist_ok=True)
p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--rustc", default=shutil.which("rustc") or
               "/workspace/locus-review/rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc")
args = p.parse_args()
records = []


def command(name, argv, error=None, tokens=()):
    argv = list(map(str, argv))
    r = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, timeout=120)
    output = r.stdout + r.stderr
    clean = "\n".join(line.rstrip() for line in output.splitlines()).rstrip()
    (OUT / f"{name}.log").write_text(clean + "\n" if clean else "")
    passed = (r.returncode != 0 and f"error[{error}]" in output) if error else (
        r.returncode == 0 and all(t in output for t in tokens))
    records.append({"name": name, "command": argv, "expected_error": error,
                    "returncode": r.returncode, "passed": passed})
    (OUT / "runs.json").write_text(json.dumps(records, indent=2) + "\n")
    print(f"{name}: {'PASS' if passed else 'FAIL'}", flush=True)
    if not passed:
        print(output)
        raise SystemExit(1)
    return output


command("rustc-version", [args.rustc, "--version", "--verbose"])
common = [args.rustc, "--edition=2024"]
lib = TARGET / "libconditional_probe.rlib"
command("library", [*common, "-Dwarnings", "--crate-type=rlib", "--crate-name=conditional_probe",
                    "rust/lib.rs", "-o", lib])
link = ["--extern", f"conditional_probe={lib}"]
for mode, flags in [("debug", []), ("optimized", ["-O"])]:
    binary = TARGET / f"tests-{mode}"
    command(f"build-tests-{mode}", [*common, *flags, "-Dwarnings", "--test", "rust/tests.rs", *link, "-o", binary])
    command(f"tests-{mode}", [binary, "--test-threads=1"], tokens=["13 passed; 0 failed"])

errors = {
    "reject_stronger_native_method": "E0276",
    "reject_ordinary_source_evidence": "E0277",
    "reject_ordinary_hasher_evidence": "E0277",
    "reject_native_eq_only_evidence": "E0277",
    "reject_implicit_associated_bound": "E0277",
    "reject_new_runtime_bound": "E0599",
    "reject_private_proof_constructor": "E0423",
}
for source in sorted((ROOT / "cases").glob("*.rs")):
    binary = TARGET / source.stem
    command(source.stem, [*common, source, *link, "-o", binary], error=errors.get(source.stem))
    if source.stem not in errors:
        command(source.stem + "-run", [binary])

command("dispatch-build", [*common, "rust/dispatch.rs", "-o", TARGET / "dispatch"])
command("dispatch-run", [TARGET / "dispatch"], tokens=[
    "weak=11 drift=22 pinned=11", "logical_receiver=33 logical_static=11"])
command("dispatch-mir", [*common, "--emit=mir", "rust/dispatch.rs", "-o", TARGET / "dispatch.mir"])
command("library-mir", [*common, "--crate-type=rlib", "--crate-name=conditional_probe",
                        "--emit=mir", "rust/lib.rs", "-o", TARGET / "library.mir"])


def functions(path):
    # Deliberately toolchain-specific textual MIR, not stable compiler DefIds.
    text = path.read_text()
    return {m.group(1): m.group(2) for m in re.finditer(r"(?ms)^fn ([^\n]+) \{\n(.*?)(?=^fn |\Z)", text)}


def selected(functions, name):
    matches = [body for head, body in functions.items() if name(head)]
    assert len(matches) == 1, f"MIR selection expected exactly one function: {len(matches)}"
    return re.findall(r"(<[^\n]+? as [^\n]+?>::\w+)(?:::<[^\n]*?>)?\(", matches[0])


d = functions(TARGET / "dispatch.mir")
w = selected(d, lambda h: h.startswith("weak("))
drift = selected(d, lambda h: h.startswith("strong_drift("))
pinned = selected(d, lambda h: h.startswith("strong_pinned("))
assert w and w != drift and w == pinned
calls = [{"case": "drift", "native": w, "refined": drift, "comparison": "REJECT"},
         {"case": "pinned", "native": w, "refined": pinned, "comparison": "MATCH"}]
receiver = selected(d, lambda h: h.startswith("logical_receiver("))
static = selected(d, lambda h: h.startswith("logical_static("))
assert w != receiver and w == static
calls.extend([
    {"case": "logical_receiver", "native": w, "refined": receiver, "comparison": "REJECT"},
    {"case": "logical_no_receiver", "native": w, "refined": static, "comparison": "MATCH"},
])
library = functions(TARGET / "library.mir")
for label, native, refined in [
    ("relay", lambda h: "::read_one(" in h, lambda h: h.startswith("relay_skeleton(")),
    ("key", lambda h: "::hash(" in h and "&Key" in h, lambda h: h.startswith("key_skeleton(")),
    ("wrapper", lambda h: "::eq(" in h and "&Wrapper<T>" in h, lambda h: h.startswith("wrapper_skeleton(")),
]:
    a, b = selected(library, native), selected(library, refined)
    assert a and a == b, (label, a, b)
    calls.append({"case": label, "native": a, "refined": b, "comparison": "MATCH"})
(OUT / "call-targets.json").write_text(json.dumps(calls, indent=2) + "\n")
print("CALL TARGETS: five matches, two rejected drifts", flush=True)

command("proof-contexts", [sys.executable, ROOT / "proof_contexts.py"], tokens=["0 failures"])
proof = json.loads((OUT / "proof-contexts.json").read_text())
summary = {"rust_tests_per_profile": 13, "profiles": ["debug", "optimized"],
           "compile_run_cases": 4, "expected_compiler_rejections": len(errors),
           "call_target_comparisons": len(calls),
           "logic_evidence": "Hand-written event-order countermodel; no compiler verification",
           "illustrations": {
               "smt_queries": len(proof["queries"]),
               "policy_examples": len(json.loads((OUT / "program-verdicts.json").read_text())),
               "context_separation_encoded_not_tested": True,
           },
           "locus_programs_compiled": 0, "all_passed": True}
(OUT / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary, sort_keys=True))
