//! NEGATIVE CONTROL: public markers below are not authenticated evidence.
pub trait Bundle: PartialEq {}
impl<T: Bundle> Bundle for Box<T> {}

pub fn assumed_forwarding<T: Bundle>(a: &std::rc::Rc<Box<T>>, b: &std::rc::Rc<Box<T>>) -> bool {
    // A Locus proof asserting this universally would be wrong.
    (a == b) == a.as_ref().eq(b.as_ref())
}
