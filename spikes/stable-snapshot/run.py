#!/usr/bin/env python3
"""Exercise ordinary Rust encodings; this is not a Locus verifier."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rustc", default=os.environ.get("RUSTC", "rustc"))
    args = parser.parse_args()
    root = Path(__file__).resolve().parent
    (root / "target").mkdir(exist_ok=True)
    (root / "results").mkdir(exist_ok=True)
    version = subprocess.check_output([args.rustc, "--version"], text=True).strip()
    cases = {
        "naive_recursive": "E0275",
        "naive_unstable_concrete": "E0277",
        "normalized_recursive": None,
        "normalized_unstable_leaf": "E0277",
        "omit_impossible_impl": None,
        "barrier_without_payload_bound": None,
    }
    results = []
    for name, error in cases.items():
        command = [args.rustc, "--edition=2024", f"cases/{name}.rs",
                   "-o", f"target/{name}"]
        compiled = subprocess.run(command, cwd=root, text=True, capture_output=True)
        log = compiled.stdout + compiled.stderr
        codes = sorted(set(re.findall(r"error\[(E\d+)\]", compiled.stderr)))
        run_exit = None
        if compiled.returncode == 0:
            executed = subprocess.run([str(root / "target" / name)], cwd=root,
                                      text=True, capture_output=True)
            run_exit = executed.returncode
            log += executed.stdout + executed.stderr
        passed = (compiled.returncode == 0 and run_exit == 0) if error is None else (
            compiled.returncode != 0 and codes == [error])
        (root / "results" / f"{name}.log").write_text(log)
        results.append(dict(case=name, expected=error or "compile and run",
                            errors=codes, compile_exit=compiled.returncode,
                            run_exit=run_exit, passed=passed))
        print(f"{'PASS' if passed else 'FAIL'} {name}: {error or 'compile and run'}")
    report = {"rustc": version, "cases": results}
    (root / "results" / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"{sum(row['passed'] for row in results)}/{len(results)} expectations matched")
    return 0 if all(row["passed"] for row in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
