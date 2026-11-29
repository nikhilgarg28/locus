#!/usr/bin/env python3
import json, subprocess, signal, resource
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
build=subprocess.run(['cargo','build','--manifest-path',str(ROOT/'Cargo.toml'),'--bin','panic-probe','--message-format=json'],text=True,capture_output=True,check=True)
items=[json.loads(s) for s in build.stdout.splitlines() if s.startswith('{')]
binary=next(i['executable'] for i in items if i.get('reason')=='compiler-artifact' and i.get('executable'))
def no_core(): resource.setrlimit(resource.RLIMIT_CORE,(0,0))
results=[]
for mode in ['single','double','arena','diverge']:
    timed=False
    try:
        p=subprocess.run([binary,mode],capture_output=True,text=True,timeout=2 if mode=='diverge' else 10,preexec_fn=no_core)
        code,out,err=p.returncode,p.stdout,p.stderr
    except subprocess.TimeoutExpired as e:
        timed=True;code=None;out=e.stdout or b'';err=e.stderr or b''
        if isinstance(out,bytes):out=out.decode()
        if isinstance(err,bytes):err=err.decode()
    if mode=='single': ok=code==0 and all(f'drop:{i}' in out for i in range(3)) and 'caught:true' in out
    elif mode=='double': ok=code==-signal.SIGABRT and 'drop:0' in out and 'drop:1' in out and 'caught:' not in out
    elif mode=='arena': ok=code==-signal.SIGABRT and 'unreachable' not in out
    else: ok=timed and 'drop:0' in out and 'drop:1' not in out and 'caught:' not in out
    (ROOT/'validation'/f'subprocess-{mode}.log').write_text(out+err)
    results.append(dict(mode=mode,exit_code=code,timed_out=timed,passed=ok))
(ROOT/'validation'/'subprocess-results.json').write_text(json.dumps(results,indent=2)+'\n')
assert all(r['passed'] for r in results)
print('4 subprocess cases pass: single panic, double-panic abort, I01 abort, bounded divergence observation')
