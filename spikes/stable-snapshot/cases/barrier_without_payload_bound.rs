#![allow(dead_code)]
trait Snapshot {}
trait StableSnapshot: Snapshot {}
impl Snapshot for u32 {}
impl StableSnapshot for u32 {}
impl<T: Snapshot> Snapshot for Box<T> {}
impl<T: StableSnapshot> StableSnapshot for Box<T> {}
impl<T: Snapshot> Snapshot for Option<T> {}
impl<T: StableSnapshot> StableSnapshot for Option<T> {}
struct External;
impl Snapshot for External {}
fn needs_stability<T: StableSnapshot>() {}
fn needs_snapshot<T: Snapshot>() {}

struct Opaque<T>(T);
impl<T> Snapshot for Opaque<T> {}
impl<T> StableSnapshot for Opaque<T> {}
struct Hidden<T> { raw: Opaque<T> }
impl<T> Snapshot for Hidden<T> {}
impl<T> StableSnapshot for Hidden<T> {}
fn main() { needs_stability::<Hidden<External>>(); }
