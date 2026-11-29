#!/usr/bin/env python3
"""Rust encoding fixtures, not Locus acceptance judgments."""
from pathlib import Path
import json,subprocess
ROOT=Path(__file__).resolve().parents[1];OUT=ROOT/'validation/compile_cases';OUT.mkdir(exist_ok=True)
build=subprocess.run(['cargo','build','--lib','--manifest-path',str(ROOT/'Cargo.toml'),'--message-format=json'],capture_output=True,text=True,check=True)
artifacts=[json.loads(x) for x in build.stdout.splitlines() if x.startswith('{')]
rlib=next(f for x in artifacts if x.get('target',{}).get('name')=='typed_content_spike' for f in x.get('filenames',[]) if f.endswith('.rlib'))
dependency_dirs=sorted({str(Path(f).parent) for a in artifacts for f in a.get('filenames',[]) if f.endswith(('.rlib','.rmeta'))})
search=[v for d in dependency_dirs for v in ('-L','dependency='+d)]
cases={
 'partial_final_identity_needs_no_snapshot':(None,'use spike::{ContentToken,Ghost,Identity};struct Final<T>(std::marker::PhantomData<fn()->T>);fn final_identity<T>(_:&Final<ContentToken<T>>)->Ghost<Identity>{panic!("typing stub only")}'),
 'unbounded_closure_owner':(None,'use spike::Owner;fn good<F:Fn()->u32>(f:F){let mut o=Owner::new(1).unwrap();assert!(o.push(f).is_ok());drop(o);}'),
 'unbounded_token_identity':(None,'use spike::{ContentToken,Ghost,Identity};fn good<T>(c:&ContentToken<T>)->Ghost<Identity>{c.identity()}'),
 'u32_normalized_read_write':(None,'use spike::{ContentToken,Ghost,Slots,read_stub,write_stub};fn good(c:&mut ContentToken<u32>){let s:Ghost<Slots<u32>>=read_stub(c);write_stub(c,s);}'),
 'alias_normalization':(None,'use spike::{ContentToken,Ghost,Slots,read_stub};type Byte=u8;fn good(c:&ContentToken<Byte>)->Ghost<Slots<u8>>{read_stub(c)}'),
 'lifetime_erased_observation':(None,"use spike::{Owner,Ghost,Slots};fn good<'a>(o:&Owner<&'a u32>)->Ghost<Slots<u32>>{o.frozen_marker()}"),
 'old_marker_does_not_hold_loan':(None,'use spike::Owner;fn good(o:&mut Owner<u32>){let old=o.frozen_marker();*o.get_mut(0).unwrap()=9;let _=old;}'),
 'no_observation_bound':('E0277','use spike::{ContentToken,read_stub};fn bad<T>(c:&ContentToken<T>){let _=read_stub(c);}'),
 'wrong_carrier_value':('E0308','use spike::{ContentToken,read_stub,write_stub};fn bad(a:&ContentToken<u8>,b:&mut ContentToken<u32>){write_stub(b,read_stub(a));}'),
 'token_not_copy':('E0382','use spike::ContentToken;fn bad<T>(c:ContentToken<T>)->(ContentToken<T>,ContentToken<T>){(c,c)}'),
 'capture_parent_during_loan':('E0502','use spike::Owner;fn bad(o:&mut Owner<u32>){let r=o.get_mut(0).unwrap();let _=o.frozen_marker();*r=9;}'),
 'borrowed_native_owner_cannot_escape':('E0515',"use spike::Owner;fn bad()->Owner<&'static u32>{let n=7;let mut o=Owner::new(1).unwrap();o.push(&n).unwrap();o}"),
 'private_content_constructor':('E0624','use spike::ContentToken;fn bad(){let _=ContentToken::<u32>::new();}'),
 'drop_bound_still_illegal':('E0367','trait Observe{}struct S<T>(T);impl<T:Observe> Drop for S<T>{fn drop(&mut self){}}'),
 # Rust accepts these negative logical dependencies. Locus must reject after
 # expanding the REAL logical snapshot, not infer safety from this compilation.
 'rust_accepts_negative_logical_shape':(None,'struct Bad{f:fn(Vec<Bad>)->u32}'),
 'rust_accepts_hidden_deferred_shape':(None,'struct Deferred<T>(std::marker::PhantomData<T>);struct Bad{f:fn(Deferred<Bad>)->u32}'),
}
results=[]
for name,(expected,source) in cases.items():
 p=OUT/(name+'.rs');p.write_text('#![allow(dead_code)]\n'+source+'\nfn main(){}\n')
 r=subprocess.run(['rustc','--edition=2024',str(p),'--extern',f'spike={rlib}',*search,'--emit=metadata','-o',str(ROOT/'target'/(name+'.rmeta'))],capture_output=True,text=True)
 err=r.stderr.replace(str(ROOT),'<spike>');(OUT/(name+'.stderr')).write_text(err)
 ok=r.returncode==0 if expected is None else r.returncode!=0 and f'error[{expected}]' in err
 results.append(dict(name=name,expected=expected or 'accept',passed=ok))
 if not ok:print(name,err)
(ROOT/'validation/compile-results.json').write_text(json.dumps(results,indent=2)+'\n')
assert all(x['passed'] for x in results)
print(f'{len(results)} Rust cases: {sum(code is None for code,_ in cases.values())} accept, {sum(code is not None for code,_ in cases.values())} reject')
