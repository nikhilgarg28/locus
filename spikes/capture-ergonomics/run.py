#!/usr/bin/env python3
"""Run Rust encoding/lexer probes and finite examples, never Locus proofs."""
import argparse
import json
import os
from pathlib import Path
import subprocess
from semantics import run as semantic_cases

ROOT = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rustc", default=os.environ.get("RUSTC", "rustc"))
    args = parser.parse_args()
    for name in ("target", "results"):
        (ROOT / name).mkdir(exist_ok=True)
    version = subprocess.check_output([args.rustc, "--version"], text=True).strip()
    results = []

    def compile_case(name, path, edition, expected):
        output = ROOT / "target" / name
        p = subprocess.run([args.rustc, f"--edition={edition}", str(path),
                            "-o", str(output)], cwd=ROOT, capture_output=True, text=True)
        log, run_exit = p.stderr, None
        if p.returncode == 0:
            r = subprocess.run([str(output)], capture_output=True, text=True)
            run_exit = r.returncode
            log += r.stdout + r.stderr
        if expected is None:
            passed = p.returncode == 0 and run_exit == 0
        else:
            passed = p.returncode != 0 and expected in p.stderr
        # Stable paths make diagnostics useful without machine-specific roots.
        log = log.replace(str(ROOT) + "/", "")
        log = "\n".join(line.rstrip() for line in log.splitlines()).rstrip()
        if log:
            log += "\n"
        (ROOT / "results" / f"{name}.log").write_text(log)
        results.append(dict(case=name, edition=edition, expected=expected or "compile and run",
                            compile_exit=p.returncode, run_exit=run_exit, passed=passed))
        print(f"{'PASS' if passed else 'FAIL'} {name}: {expected or 'compile and run'}")

    encodings = {
        "projection_inference": "E0283",
        "projection_explicit": None,
        "conditional_bounds": None,
        "missing_model": "E0277",
        "partial_capture": None,
        "whole_capture": "E0599",
        "snapshot_only": None,
        "final_token": None,
        "associated_where": "E0277",
        "associated_supertrait": None,
    }
    for name, expected in encodings.items():
        compile_case(name, ROOT / "cases" / f"{name}.rs", 2024, expected)

    # A token-tree macro discards its input. Success tests Rust LEXING/token
    # capture, not the Locus grammar, logical context, expansion or type checking.
    tokens = {
        "compact": ("x#", "prefix `x` is unknown"),
        "method": ("x#.len()", "prefix `x` is unknown"),
        "index": ("x#[i]", "prefix `x` is unknown"),
        "field": ("p.field#", "prefix `field` is unknown"),
        "spaced": ("x #.len()", None),
        "parenthesized": ("(x)#.len()", None),
        "final": ("final!(x)#", None),
        "raw_identifier": ("r#type#", None),
        "nested_compact": ("fn f() -> (r:T) # { p: @(r# === self#) }", "invalid character"),
        "nested_spaced": ("fn f() -> (r:T) # { p: @(r # === self #) }", None),
    }
    for edition in (2021, 2024):
        for name, (body, expected) in tokens.items():
            file = ROOT / "target" / f"tokens_{name}_{edition}.rs"
            file.write_text("macro_rules! capture { ($($t:tt)*) => {}; }\n"
                            + "capture! { " + body + " }\nfn main() {}\n")
            compile_case(f"tokens_{name}_{edition}", file, edition, expected)

    semantics = semantic_cases()
    report = {"rustc": version, "rust_cases": results, "semantic_cases": semantics,
              "limits": "No Locus parser/typechecker/proof checker or performance/usability study."}
    (ROOT / "results" / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"{sum(r['passed'] for r in results)}/{len(results)} Rust expectations matched; "
          f"{len(semantics)} finite examples passed; no Locus compilation")
    return 0 if all(r["passed"] for r in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
