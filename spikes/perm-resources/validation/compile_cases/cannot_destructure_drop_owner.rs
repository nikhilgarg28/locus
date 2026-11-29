// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
struct D {p:Perm<Exclusive>} impl Drop for D {fn drop(&mut self) {}} fn take(d:D)->Perm<Exclusive> {d.p}
}
