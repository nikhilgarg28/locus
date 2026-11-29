#!/usr/bin/env python3
"""Run Miri and preserve its actual toolchain, command and relevant flags."""
from pathlib import Path
import json, os, subprocess
ROOT = Path(__file__).resolve().parents[1]
label = os.environ.get('MIRI_RESULT_LABEL', 'miri-default')
assert label in {'miri-default', 'miri-tree'}
command = ['cargo', 'miri', 'test', '--lib', '--manifest-path', str(ROOT / 'Cargo.toml')]
versions = {}
for name, cmd in [('rustc', ['rustc', '--version', '--verbose']),
                  ('cargo', ['cargo', '--version']),
                  ('miri', ['cargo', 'miri', '--version'])]:
    result = subprocess.run(cmd, text=True, capture_output=True, check=True)
    versions[name] = result.stdout.strip()
environment = {k: os.environ.get(k) for k in
               ['RUSTUP_TOOLCHAIN', 'MIRIFLAGS', 'CARGO_TARGET_DIR', 'XDG_CACHE_HOME']}
result = subprocess.run(command, text=True, capture_output=True)
metadata = dict(command=command, environment=environment, versions=versions,
                exit_code=result.returncode)
(ROOT / 'validation' / (label + '-metadata.json')).write_text(json.dumps(metadata, indent=2) + '\n')
(ROOT / 'validation' / (label + '.log')).write_text(
    (json.dumps(metadata, indent=2) + '\n\n' + result.stdout + result.stderr).rstrip() + '\n')
print(label + (': PASS' if result.returncode == 0 else ': FAIL'), flush=True)
raise SystemExit(result.returncode)
