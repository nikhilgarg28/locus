#!/usr/bin/env python3
import json, subprocess, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]; OUT=ROOT/'validation'
commands=[
 ('format',['cargo','fmt','--manifest-path',str(ROOT/'Cargo.toml'),'--','--check']),
 ('rust-debug',['cargo','test','--manifest-path',str(ROOT/'Cargo.toml')]),
 ('rust-release',['cargo','test','--release','--manifest-path',str(ROOT/'Cargo.toml')]),
 ('compile',[sys.executable,str(OUT/'compile_cases.py')]),
 ('subprocess',[sys.executable,str(OUT/'subprocess_cases.py')]),
 ('resource-model',[sys.executable,str(OUT/'resource_model.py')]),
 ('content-model',[sys.executable,str(OUT/'content_model.py')]),
 ('phase-model',[sys.executable,str(OUT/'phase_model.py')]),
]
results=[]
for name,cmd in commands:
 run=subprocess.run(cmd,text=True,capture_output=True)
 output=(run.stdout+run.stderr).replace(str(ROOT),'<spike>')
 (OUT/(name+'.log')).write_text(output)
 results.append(dict(name=name,exit_code=run.returncode,command=[x.replace(str(ROOT),'<spike>') for x in cmd]))
 print(name+(': PASS' if run.returncode==0 else ': FAIL'),flush=True)
 if run.returncode:print(output)
version=subprocess.run(['rustc','--version'],capture_output=True,text=True,check=True).stdout.strip()
(OUT/'results.json').write_text(json.dumps({'rustc':version,'checks':results},indent=2)+'\n')
assert all(r['exit_code']==0 for r in results)
