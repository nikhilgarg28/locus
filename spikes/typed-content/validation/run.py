#!/usr/bin/env python3
from pathlib import Path
import subprocess,json,sys
ROOT=Path(__file__).resolve().parents[1];OUT=ROOT/'validation'
commands=[('format',['cargo','fmt','--manifest-path',str(ROOT/'Cargo.toml'),'--','--check']),
          ('rust-debug',['cargo','test','--manifest-path',str(ROOT/'Cargo.toml')]),
          ('rust-release',['cargo','test','--release','--manifest-path',str(ROOT/'Cargo.toml')]),
          ('compile',[sys.executable,str(OUT/'compile_cases.py')]),
          ('model',[sys.executable,str(OUT/'model.py')])]
results=[]
for name,cmd in commands:
 r=subprocess.run(cmd,capture_output=True,text=True)
 (OUT/(name+'.log')).write_text((r.stdout+r.stderr).replace(str(ROOT),'<spike>'))
 results.append(dict(name=name,exit_code=r.returncode,command=[x.replace(str(ROOT),'<spike>') for x in cmd]))
 print(name+(': PASS' if r.returncode==0 else ': FAIL'),flush=True)
 if r.returncode:print(r.stdout+r.stderr)
version=subprocess.run(['rustc','--version'],capture_output=True,text=True,check=True).stdout.strip()
(OUT/'results.json').write_text(json.dumps(dict(rustc=version,checks=results),indent=2)+'\n')
assert all(x['exit_code']==0 for x in results)
