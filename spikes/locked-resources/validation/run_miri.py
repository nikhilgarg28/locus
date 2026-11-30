#!/usr/bin/env python3
"""Record Miri's actual toolchain, command and relevant environment."""
from pathlib import Path
import json
import os
import subprocess

ROOT = Path(__file__).resolve().parents[1]
label = os.environ.get("MIRI_RESULT_LABEL", "miri-default")
assert label in {"miri-default", "miri-tree"}
command = ["cargo", "miri", "test", "--manifest-path", str(ROOT / "Cargo.toml")]
versions = {}
for name, cmd in [("rustc", ["rustc", "--version", "--verbose"]),
                  ("cargo", ["cargo", "--version"]),
                  ("miri", ["cargo", "miri", "--version"])]:
    versions[name] = subprocess.run(cmd, text=True, capture_output=True, check=True).stdout.strip()
environment = {key: os.environ.get(key) for key in
               ["RUSTUP_TOOLCHAIN", "MIRIFLAGS", "CARGO_TARGET_DIR", "XDG_CACHE_HOME"]}
result = subprocess.run(command, text=True, capture_output=True)
metadata = dict(command=command, environment=environment, versions=versions,
                exit_code=result.returncode)
(ROOT / "validation" / (label + ".json")).write_text(json.dumps(metadata, indent=2) + "\n")
(ROOT / "validation" / (label + ".log")).write_text(result.stdout + result.stderr)
print(label + (": PASS" if result.returncode == 0 else ": FAIL"))
raise SystemExit(result.returncode)
