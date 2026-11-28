//! Hand-lowered shapes. Markers test rustc bounds, never certify propositions.
#![forbid(unsafe_code)]

use std::hash::{BuildHasher, Hash, Hasher};
use std::marker::PhantomData;

pub trait Source {
    fn read(&mut self) -> u32;
}
pub trait SmallSourceEvidence: Source {}
pub struct Small(pub u32);
impl Source for Small {
    fn read(&mut self) -> u32 {
        self.0 % 4
    }
}
impl SmallSourceEvidence for Small {}
pub struct Ordinary(pub u32);
impl Source for Ordinary {
    fn read(&mut self) -> u32 {
        self.0
    }
}

pub trait Reader {
    fn read_one<S: Source>(&self, source: &mut S) -> u32;
}
pub struct Relay;
macro_rules! read_body {
    ($s:ident) => {
        <S as Source>::read($s)
    };
}
impl Reader for Relay {
    fn read_one<S: Source>(&self, source: &mut S) -> u32 {
        read_body!(source)
    }
}

/// Typing-only artifacts. No inhabited Rust token here establishes a proposition.
pub mod checking {
    use super::*;
    pub enum SmallResult {}
    pub enum HashEffect {}
    pub enum EqResult {}
    pub struct Proof<P>(PhantomData<fn() -> P>);
    fn obligation<P>() -> Proof<P> {
        panic!("typing skeleton must never execute")
    }

    pub trait SmallReaderEvidence: Reader {}
    impl SmallReaderEvidence for Relay {}

    pub fn relay_skeleton<S: SmallSourceEvidence>(source: &mut S) -> (u32, Proof<SmallResult>) {
        let n = read_body!(source);
        (n, obligation())
    }

    pub trait HasherEvidence: Hasher {
        type State;
    }
    pub trait HashEvidence: Hash {}
    impl HashEvidence for Key {}
    impl HasherEvidence for Tagged {
        type State = u64;
    }
    impl HasherEvidence for ByteSum {
        type State = u64;
    }

    pub fn key_skeleton<H: HasherEvidence>(key: &Key, state: &mut H) -> Proof<HashEffect> {
        key_body!(key, state);
        obligation()
    }

    // A caller binds a proof-shaped result, but this function is never run.
    pub fn refined_caller<S: SmallSourceEvidence, H: HasherEvidence>(s: &mut S, h: &mut H) {
        let (_n, _small) = relay_skeleton(s);
        let _effect: Proof<HashEffect> = key_skeleton(&Key { id: 7, kind: 2 }, h);
    }

    pub trait EqEvidence: PartialEq {}
    impl EqEvidence for u32 {}
    impl<T: EqEvidence> EqEvidence for Wrapper<T> {}
    pub fn wrapper_skeleton<T: EqEvidence>(
        a: &Wrapper<T>,
        b: &Wrapper<T>,
    ) -> (bool, Proof<EqResult>) {
        (eq_body!(a, b), obligation())
    }

    // The runtime associated type stays B::Hasher. Extra evidence is local to
    // this checking signature; Rust does not always elaborate associated bounds.
    pub trait BuilderEvidence: BuildHasher
    where
        Self::Hasher: HasherEvidence,
    {
    }
    impl BuilderEvidence for Seeded {}
    pub fn builder_skeleton<B: BuilderEvidence>(b: &B) -> B::Hasher
    where
        B::Hasher: HasherEvidence,
    {
        <B as BuildHasher>::build_hasher(b)
    }
}

macro_rules! key_body {
    ($key:ident, $h:ident) => {{
        <H as Hasher>::write_u32($h, $key.id);
        <H as Hasher>::write_u8($h, $key.kind);
    }};
}
pub(crate) use key_body;

#[derive(Clone, Copy)]
pub struct Key {
    pub id: u32,
    pub kind: u8,
}
impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        key_body!(self, state);
    }
}

macro_rules! eq_body {
    ($a:ident, $b:ident) => {
        <T as PartialEq>::eq(&$a.0, &$b.0)
    };
}
pub(crate) use eq_body;
pub struct Wrapper<T>(pub T);
impl<T: PartialEq> PartialEq for Wrapper<T> {
    fn eq(&self, other: &Self) -> bool {
        eq_body!(self, other)
    }
}
#[derive(PartialEq)]
pub struct NativeEqOnly(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Bytes(Vec<u8>),
    U32(u32),
    U8(u8),
}
pub fn trace(k: &Key) -> Vec<Event> {
    vec![Event::U32(k.id), Event::U8(k.kind)]
}

#[derive(Default)]
pub struct Tagged(pub u64);
pub fn tagged_step(s: u64, e: &Event) -> u64 {
    match e {
        Event::U32(n) => s.rotate_left(7) ^ (u64::from(*n) + 0x1234_0000),
        Event::U8(n) => s.rotate_left(11) ^ (u64::from(*n) + 0x5678_0000),
        Event::Bytes(bs) => bs
            .iter()
            .fold(s ^ 0xabcd, |s, b| s.rotate_left(3) ^ u64::from(*b)),
    }
}
impl Hasher for Tagged {
    fn write(&mut self, bytes: &[u8]) {
        self.0 = tagged_step(self.0, &Event::Bytes(bytes.to_vec()));
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = tagged_step(self.0, &Event::U32(n));
    }
    fn write_u8(&mut self, n: u8) {
        self.0 = tagged_step(self.0, &Event::U8(n));
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

#[derive(Default)]
pub struct ByteSum(pub u64);
impl Hasher for ByteSum {
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = self.0.wrapping_add(u64::from(*b));
        }
    }
    fn finish(&self) -> u64 {
        self.0
    }
    // write_u32 deliberately uses the standard default, including endianness.
}
pub fn sum_step(s: u64, e: &Event) -> u64 {
    let bytes = match e {
        Event::Bytes(bs) => bs.clone(),
        Event::U32(n) => n.to_ne_bytes().to_vec(),
        Event::U8(n) => vec![*n],
    };
    bytes.iter().fold(s, |a, b| a.wrapping_add(u64::from(*b)))
}
pub fn run(mut s: u64, events: &[Event], step: fn(u64, &Event) -> u64) -> u64 {
    for e in events {
        s = step(s, e);
    }
    s
}

pub struct Seeded(pub u64);
impl BuildHasher for Seeded {
    type Hasher = Tagged;
    fn build_hasher(&self) -> Tagged {
        Tagged(self.0)
    }
}

// Runtime recorder used only to observe native behavior in tests. It is NOT
// proposed ghost storage or compiler-maintained instrumentation.
#[derive(Default)]
pub struct Recorder(pub Vec<Event>);
impl Hasher for Recorder {
    fn write(&mut self, bs: &[u8]) {
        self.0.push(Event::Bytes(bs.to_vec()));
    }
    fn write_u32(&mut self, n: u32) {
        self.0.push(Event::U32(n));
    }
    fn write_u8(&mut self, n: u8) {
        self.0.push(Event::U8(n));
    }
    fn finish(&self) -> u64 {
        0
    }
}

pub struct PanicsAfterWrite {
    pub state: u64,
    pub invariant: bool,
}
impl Hasher for PanicsAfterWrite {
    fn write(&mut self, bs: &[u8]) {
        self.state += bs.len() as u64;
        // Ordinary Rust allows a false boolean certificate. A Locus proof
        // field must not be represented or accepted this way.
        self.invariant = false;
        panic!("partial write");
    }
    fn finish(&self) -> u64 {
        self.state
    }
}

// Harmless counterexample to treating erased type-checking as invariant proof.
pub fn erase_only_bad_sealed<S: Source>(s: &mut S) -> (u32, PhantomData<()>) {
    (s.read(), PhantomData)
}
