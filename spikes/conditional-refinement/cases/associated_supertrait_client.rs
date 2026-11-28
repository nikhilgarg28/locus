use conditional_probe::Seeded;
use conditional_probe::checking::{BuilderEvidence, HasherEvidence, builder_skeleton};
use std::hash::Hasher;

fn needs_evidence<H: HasherEvidence>(h: H) -> H {
    h
}

fn first<B: BuilderEvidence>(b: &B) -> B::Hasher {
    needs_evidence(builder_skeleton(b))
}

// The implied bound also survives one more generic downstream caller.
fn second<B: BuilderEvidence>(b: &B) -> B::Hasher {
    first(b)
}

fn main() {
    assert_eq!(second(&Seeded(17)).finish(), 17);
}
