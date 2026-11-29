#!/usr/bin/env python3
"""Reproduce stable Rust and finite-model checks; no network dependencies."""
import json, os, subprocess, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/"validation"
commands=[
    ("format",["cargo","fmt","--manifest-path",str(ROOT/"Cargo.toml"),"--","--check"]),
    ("rust-debug",["cargo","test","--manifest-path",str(ROOT/"Cargo.toml")]),
    ("rust-release",["cargo","test","--release","--manifest-path",str(ROOT/"Cargo.toml")]),
    ("algebra",[sys.executable,str(OUT/"algebra.py")]),
    ("shared-validation",[sys.executable,str(OUT/"shared_validation.py")]),
    ("compile",[sys.executable,str(OUT/"compile_cases.py")]),
]
results=[]
for name,cmd in commands:
    p=subprocess.run(cmd,text=True,capture_output=True)
    output=(p.stdout+p.stderr).replace(str(ROOT),"<spike>").rstrip("\n")
    if output: output += "\n"
    (OUT/(name+".log")).write_text(output)
    results.append(dict(name=name,command=[x.replace(str(ROOT),"<spike>") for x in cmd],exit_code=p.returncode))
    print(f"{name}: {'PASS' if p.returncode==0 else 'FAIL'}",flush=True)
    if p.returncode: print(output)
version=subprocess.run(["rustc","--version"],text=True,capture_output=True,check=True).stdout.strip()
(OUT/"results.json").write_text(json.dumps({"rustc":version,"checks":results},indent=2)+"\n")
assert all(r["exit_code"]==0 for r in results)
