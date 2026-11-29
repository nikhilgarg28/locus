// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
let mut f=file::FileOwner::open(std::path::Path::new("unused")).unwrap(); let _=f.sync_then_release(); let _=f.read_byte();
}
