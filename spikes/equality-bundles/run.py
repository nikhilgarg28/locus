#!/usr/bin/env python3
"""Run real Rust probes and the separate, finite registration model."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "results"
OUT.mkdir(exist_ok=True)
RUSTC = os.environ.get("RUSTC", "rustc")
commands = []


def run(label, argv, expect=0, diagnostic=None):
    p = subprocess.run(argv, cwd=ROOT, text=True, capture_output=True)
    (OUT / f"{label}.log").write_text(p.stdout + p.stderr)
    passed = (p.returncode == 0) if expect == 0 else (p.returncode != 0)
    if diagnostic:
        passed &= diagnostic in p.stderr
    commands.append({"label": label, "argv": argv, "exit": p.returncode,
                     "expected": expect, "diagnostic": diagnostic, "passed": passed})
    print(f"{'PASS' if passed else 'FAIL'} {label}")
    if not passed:
        print(p.stdout + p.stderr)
    return passed


ok = run("toolchain", [RUSTC, "-vV"])
with tempfile.TemporaryDirectory(prefix="locus-equality-") as build:
    build = Path(build)
    for mode, flags in [("debug", []), ("release", ["-O"])]:
        binary = str(build / f"runtime-{mode}")
        compiled = run(f"compile-runtime-{mode}", [RUSTC, "--edition=2021", "--test",
                       "rust/runtime.rs", *flags, "-o", binary])
        ok &= compiled
        if compiled:
            ok &= run(f"runtime-{mode}", [binary, "--nocapture"])
    externs = []
    for lib in ["naive_upstream", "witness_api"]:
        path = str(build / f"lib{lib}.rlib")
        ok &= run(f"compile-{lib}", [RUSTC, "--edition=2021", "--crate-type=rlib",
                  "--crate-name", lib, f"rust/{lib}.rs", "-o", path])
        externs.extend(["--extern", f"{lib}={path}"])
    manifest = json.loads((ROOT / "rust/cases/manifest.json").read_text())
    for name, diagnostic in manifest.items():
        binary = str(build / name)
        compiled = run(f"compile-{name}", [RUSTC, "--edition=2021",
                       f"rust/cases/{name}.rs", *externs, "-o", binary],
                       expect=1 if diagnostic else 0, diagnostic=diagnostic)
        ok &= compiled
        if compiled and not diagnostic:
            ok &= run(name, [binary])

if (ROOT / "test_model.py").exists():
    ok &= run("registration-model", [sys.executable, "-m", "unittest", "-v", "test_model"])

# Stable paths keep recorded commands and diagnostics reviewable across runs.
for command in commands:
    command["argv"] = [arg.replace(str(build), "<build>") for arg in command["argv"]]
for log in OUT.glob("*.log"):
    content = log.read_text().replace(str(build), "<build>").rstrip()
    log.write_text(content + "\n" if content else "")
(OUT / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
print(f"{sum(c['passed'] for c in commands)}/{len(commands)} command checks passed")
sys.exit(0 if ok else 1)
