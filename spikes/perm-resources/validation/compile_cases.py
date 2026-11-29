#!/usr/bin/env python3
"""Compile adversarial checking encodings. Accepted != verified Locus."""
import json, os, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
CASES=[
 ("move_twice",False,"E0382",'let p=fresh_exclusive(); drop(p); drop(p);'),
 ("clone_permission",False,"E0599",'let p=fresh_exclusive(); let _=p.clone();'),
 ("free_during_range_loan",False,"E0505",'let mut b=memory::Buffer::try_with_capacity(1).unwrap(); b.try_push(1).unwrap(); let (mut a,_)=b.split_mut(1); drop(b); a.as_mut_slice()[0]=2;'),
 ("grow_during_range_loan",False,"E0499",'let mut b=memory::Buffer::try_with_capacity(1).unwrap(); b.try_push(1).unwrap(); let (mut a,_)=b.split_mut(1); b.try_push(2).unwrap(); a.as_mut_slice()[0]=2;'),
 ("cell_write_during_read",False,"E0502",'cell::with_cell(1,|c,mut p| {let r=c.get(&p); *c.get_mut(&mut p)=2; println!("{}",r);});'),
 ("wrong_cell_brand",False,"E0521",'cell::with_cell(1,|a,mut p| {cell::with_cell(2,|b,_q| { *b.get_mut(&mut p)=3; }); drop(a);});'),
 ("wrong_arena_brand",False,"E0521",'arena::with_arena(|mut a| {let h=a.push(1); arena::with_arena(|mut b| {b.push(2); println!("{}",b.get(&h));});});'),
 ("handle_move_twice",False,"E0382",'arena::with_arena(|mut a| {let h=a.push(1); let other=h; println!("{}",a.get(&h)); drop(other);});'),
 ("file_after_release",False,"E0382",'let mut f=file::FileOwner::open(std::path::Path::new("unused")).unwrap(); let _=f.sync_then_release(); let _=f.read_byte();'),
 ("private_constructor",False,"E0624",'let _=Perm::<Exclusive>::after_contract();'),
 ("permission_carries_not_send",False,"E0277",'fn send<T: Send>() {} send::<Perm<std::rc::Rc<()>>>();'),
 ("permission_carries_not_sync",False,"E0277",'fn sync<T: Sync>() {} sync::<Perm<std::cell::Cell<()>>>();'),
 ("drop_cannot_move_field",False,"E0507",'struct D {p:Perm<Exclusive>} impl Drop for D {fn drop(&mut self) {drop(self.p);}}'),
 ("cannot_destructure_drop_owner",False,"E0509",'struct D {p:Perm<Exclusive>} impl Drop for D {fn drop(&mut self) {}} fn take(d:D)->Perm<Exclusive> {d.p}'),
 ("cell_reference_cannot_escape_brand",False,"lifetime may not live long enough",'let _escaped=cell::with_cell(1,|c,p| c.get(&p));'),
 ("zst_result_changes_trait_signature",False,"E0053",'trait Native {fn call()->u8;} struct A; impl Native for A {fn call()->(u8,Perm<Exclusive>) {(0,fresh_exclusive())}}'),
 ("aliases_pass_rust_shared_borrow_check",True,"",'let p=fresh_exclusive(); shared_pair(&p,&p);'),
 ("exclusive_validation_rejects_aliases",False,"E0499",'let mut p=fresh_exclusive(); exclusive_pair(&mut p,&mut p);'),
 ("exclusive_validation_accepts_distinct_tokens",True,"",'let mut p=fresh_exclusive(); let mut q=fresh_exclusive(); exclusive_pair(&mut p,&mut q);'),
 ("same_type_does_not_check_instance",True,"",'let p=fresh_exclusive(); let q=fresh_exclusive(); shared_pair(&p,&q);'),
 ("permissions_are_affine_not_must_finish",True,"",'let p=fresh_exclusive(); std::mem::forget(p);'),
 ("two_disjoint_live_ranges",True,"",'let mut b=memory::Buffer::try_with_capacity(2).unwrap(); b.try_push(1).unwrap(); b.try_push(2).unwrap(); let (mut a,mut c)=b.split_mut(1); a.as_mut_slice()[0]=4; c.as_mut_slice()[0]=5; assert_eq!(b.as_slice(),&[4,5]);'),
 ("sealed_token_native_cell_transport",True,"",'let c=std::cell::Cell::new(Some(fresh_exclusive())); let p=c.take().unwrap(); drop(p);'),
 ("sealed_token_native_mutex_transport",True,"",'let m=std::sync::Mutex::new(fresh_exclusive()); let g=m.lock().unwrap(); shared_pair(&g,&g);'),
 ("returning_two_references_from_parent_borrow",True,"",'fn split(x:&mut [u32])->(&mut [u32],&mut [u32]) {x.split_at_mut(1)} let mut x=[1,2]; let (a,b)=split(&mut x); a[0]=3; b[0]=4;'),
 ("fractional_description_does_not_create_a_token",True,"",'let description=(1u32,2u32); let copied=description; assert_eq!(description,copied);'),
]

def run():
    env=os.environ.copy()
    subprocess.run(["cargo","build","--manifest-path",str(ROOT/"Cargo.toml")],check=True,env=env)
    target=Path(env.get("CARGO_TARGET_DIR",ROOT/"target"))
    if not target.is_absolute(): target=Path.cwd()/target
    lib=target/"debug/libperm_resources_spike.rlib"
    assert lib.exists(),lib
    out=ROOT/"validation/compile_cases"; out.mkdir(exist_ok=True)
    binaries=ROOT/"target/probes"; binaries.mkdir(exist_ok=True)
    results=[]
    for name,accept,diagnostic,body in CASES:
        source=out/(name+".rs")
        source.write_text('// Rust typing probe, not Locus proof evidence.\nuse perm_resources_spike::*;\nfn main() {\n'+body+'\n}\n')
        p=subprocess.run(["rustc","--edition=2024",str(source),"--extern",f"perm_resources_spike={lib}","-L",f"dependency={target/'debug/deps'}","-o",str(binaries/name)],text=True,capture_output=True)
        stderr=p.stderr.replace(str(ROOT),"<spike>").rstrip("\n")
        (out/(name+".stderr")).write_text(stderr+"\n" if stderr else "")
        matched=(p.returncode==0)==accept and (accept or diagnostic in p.stderr)
        if p.returncode==0 and accept: subprocess.run([str(binaries/name)],check=True)
        results.append(dict(name=name,expected="accept" if accept else "reject",diagnostic=diagnostic,matched=matched))
    (ROOT/"validation/compile-results.json").write_text(json.dumps(results,indent=2)+"\n")
    bad=[r for r in results if not r["matched"]]
    print(f"Rust checking encodings: {len(results)-len(bad)}/{len(results)} matched ({sum(r['expected']=='reject' for r in results)} expected rejects)")
    assert not bad,bad

if __name__=="__main__":run()
