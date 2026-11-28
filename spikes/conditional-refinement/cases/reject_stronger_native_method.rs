use conditional_probe::*;
struct Bad;
impl Reader for Bad {
    fn read_one<S: SmallSourceEvidence>(&self, s: &mut S) -> u32 {
        s.read()
    }
}
fn main() {}
