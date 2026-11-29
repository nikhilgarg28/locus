#!/usr/bin/env python3
"""Rust ownership/encoding tests. These are not Locus accept/reject judgments."""
import json, os, subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'validation'/'compile_cases'; OUT.mkdir(exist_ok=True)
p=subprocess.run(['cargo','build','--manifest-path',str(ROOT/'Cargo.toml'),'--lib','--message-format=json'],text=True,capture_output=True,check=True)
artifacts=[json.loads(line) for line in p.stdout.splitlines() if line.startswith('{')]
rlib=next(f for a in artifacts if a.get('reason')=='compiler-artifact' for f in a.get('filenames',[]) if f.endswith('.rlib'))
cases={
 'token_move_twice': ('E0382','use spike::tokens::Perm; fn bad(p:Perm<u32>)->(Perm<u32>,Perm<u32>){(p,p)}'),
 'active_buffer_loan': ('E0505','use spike::Buffer; fn bad(){let mut b=Buffer::with_capacity(2).unwrap();b.push(7u32).unwrap();let r=&b[0];drop(b);println!("{}",r);}'),
 'borrowed_element_escape': ('E0515',"use spike::Buffer; fn bad()->Buffer<&'static u32>{let x=7;let mut b=Buffer::with_capacity(1).unwrap();b.push(&x).unwrap();b}"),
 'non_send_element': ('E0277','use spike::Owned; use std::rc::Rc; fn send<T:Send>(){} fn bad(){send::<Owned<Rc<u32>>>();}'),
 'non_sync_element': ('E0277','use spike::Owned; use std::cell::Cell; fn sync<T:Sync>(){} fn bad(){sync::<Owned<Cell<u32>>>();}'),
 'plain_element_send_sync': (None,'use spike::{Owned,Buffer}; fn both<T:Send+Sync>(){} fn good(){both::<Owned<u32>>();both::<Buffer<u32>>();}'),
 'pinned_owner_extract': ('E0277','use spike::Owned; use std::{pin::Pin,marker::PhantomPinned}; fn bad(p:Pin<Owned<PhantomPinned>>){let _=Pin::into_inner(p);}'),
 'pinned_pointee_mutable': ('E0277','use spike::Owned; use std::{pin::Pin,marker::PhantomPinned}; fn bad(mut p:Pin<Owned<PhantomPinned>>){let _=p.as_mut().get_mut();}'),
 'descriptor_is_private': ('E0616','use spike::Owned; fn bad(p:Owned<u32>){let _=p.allocation;}'),
 'drop_adds_snapshot_bound': ('E0367','trait Snapshot {} struct Owner<T>(T); impl<T:Snapshot> Drop for Owner<T>{fn drop(&mut self){}}'),
 'conditional_certificate_encoding': (None,'trait Snapshot {} struct Owner<T>(T); impl<T> Drop for Owner<T>{fn drop(&mut self){}} trait CertifiedDrop:Drop{} impl<T:Snapshot> CertifiedDrop for Owner<T>{}'),
 'rust_allows_whole_owner_after_mutation': (None,'struct Owner{field:u32} impl Owner{fn observe(&self)->u32{self.field}} impl Drop for Owner{fn drop(&mut self){self.field=0;let _=self.observe();}}'),
 'direct_destructor_call': ('E0040','struct Owner; impl Drop for Owner{fn drop(&mut self){}} fn bad(mut o:Owner){Drop::drop(&mut o);}'),
 'move_field_of_drop_owner': ('E0509','use spike::tokens::Perm; struct Owner{p:Perm<u32>} impl Drop for Owner{fn drop(&mut self){}} fn bad(o:Owner)->Perm<u32>{o.p}'),
 'reuse_borrowed_token': ('E0499','use spike::tokens::{Perm,update_in_place};fn bad(p:&mut Perm<u32>){let r=&mut *p;update_in_place(p);update_in_place(r);}'),
}
results=[]
for name,(code,src) in cases.items():
    path=OUT/(name+'.rs');path.write_text('#![allow(dead_code,drop_bounds)]\n'+src+'\nfn main(){}\n')
    run=subprocess.run(['rustc','--edition=2024',str(path),'--extern',f'spike={rlib}','-L',str(Path(rlib).parent),'--emit=metadata','-o',str(ROOT/'target'/(name+'.rmeta'))],text=True,capture_output=True)
    stderr=run.stderr.replace(str(ROOT),'<spike>'); (OUT/(name+'.stderr')).write_text(stderr)
    ok=(run.returncode==0) if code is None else run.returncode!=0 and ('error['+code+']') in stderr
    results.append(dict(name=name,expected=code or 'accept',exit_code=run.returncode,passed=ok))
    if not ok: print(name,stderr)
(ROOT/'validation'/'compile-results.json').write_text(json.dumps(results,indent=2)+'\n')
assert all(r['passed'] for r in results)
print(f"{len(results)} Rust compile cases: {sum(c is None for c,_ in cases.values())} accept, {sum(c is not None for c,_ in cases.values())} reject")
