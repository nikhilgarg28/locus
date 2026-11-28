use conditional_probe::checking::*;
use std::hash::BuildHasher;
// Retain the failing older spelling as a contrast to the supported encoding.
trait WhereBuilderEvidence: BuildHasher
where
    Self::Hasher: HasherEvidence,
{
}
fn check<B: WhereBuilderEvidence>(_: &B) {}
fn main() {}
