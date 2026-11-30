#!/usr/bin/env python3
"""Compile separate Rust crates. No Locus parsing, export, or proof checking."""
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


def run(label, argv, diagnostic=None):
    p = subprocess.run(argv, cwd=ROOT, text=True, capture_output=True)
    (OUT / f"{label}.log").write_text(p.stdout + p.stderr)
    passed = (p.returncode != 0 and diagnostic in p.stderr) if diagnostic else p.returncode == 0
    commands.append({"label": label, "argv": argv, "exit": p.returncode,
                     "expected_diagnostic": diagnostic, "passed": passed})
    print(f"{'PASS' if passed else 'FAIL'} {label}")
    if not passed:
        print(p.stdout + p.stderr)
    return passed


ok = run("toolchain", [RUSTC, "-vV"])
with tempfile.TemporaryDirectory(prefix="locus-sealed-interop-") as tmp:
    build = Path(tmp)
    # Compile ALL crates in each mode; downstream only sees rlibs and metadata.
    for mode, flags in [("debug", []), ("release", ["-O"])]:
        dest = build / mode
        dest.mkdir()
        common = [RUSTC, "--edition=2024", *flags, "-L", f"dependency={dest}"]
        externs = []
        libraries_ok = True
        for lib in ["sealed_api", "native_client", "bad_exports"]:
            path = dest / f"lib{lib}.rlib"
            compiled = run(f"compile-{lib}-{mode}", common + ["--crate-type=rlib",
                           "--crate-name", lib, f"rust/{lib}.rs", *externs, "-o", str(path)])
            ok &= compiled
            libraries_ok &= compiled
            externs += ["--extern", f"{lib}={path}"]
        binary = str(dest / "validation")
        if libraries_ok:
            compiled = run(f"compile-tests-{mode}", common + ["--test", "rust/validation.rs",
                           *externs, "-o", binary])
            ok &= compiled
            if compiled:
                ok &= run(f"tests-{mode}", [binary, "--test-threads=1"])
        if mode == "debug" and libraries_ok:
            for name, diagnostic in json.loads((ROOT / "rust/cases/manifest.json").read_text()).items():
                ok &= run(f"reject-{name}", common + [f"rust/cases/{name}.rs", *externs,
                          "-o", str(dest / name)], diagnostic)
    ok &= run("format", [os.environ.get("RUSTFMT", "rustfmt"), "--edition=2024", "--check",
                         *[str(p.relative_to(ROOT)) for p in sorted((ROOT / "rust").rglob("*.rs"))]])

for command in commands:
    command["argv"] = [arg.replace(tmp, "<build>") for arg in command["argv"]]
for log in OUT.glob("*.log"):
    content = log.read_text().replace(tmp, "<build>").rstrip()
    log.write_text(content + "\n" if content else "")
(OUT / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
print(f"{sum(c['passed'] for c in commands)}/{len(commands)} command checks passed")
sys.exit(0 if ok else 1)
