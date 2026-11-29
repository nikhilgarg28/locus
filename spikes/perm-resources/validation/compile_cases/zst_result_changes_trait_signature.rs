// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
trait Native {fn call()->u8;} struct A; impl Native for A {fn call()->(u8,Perm<Exclusive>) {(0,fresh_exclusive())}}
}
