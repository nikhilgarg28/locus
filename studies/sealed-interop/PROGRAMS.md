# Annotated sealed-value interop sources

Generated from the source files by render_programs.py. These are future
Locus workloads and a native intermediary, not compiled proofs. See README.md.

## provider/src/lib.lc

```locus
// Future Locus provider. No Rust caller can write either field independently.
// Model is automatically structural. Copy/Clone still need checked generation;
// the executable Rust mirror does not validate that generation.
#[derive(Clone, Copy)]
pub struct Small {
    value: u32,
    bounded: @(value < 100),
}

impl Small {
    // Native Rust can call this: its runtime branch establishes the invariant.
    pub fn try_new(value: u32) -> Option<Self> {
        if value < 100 {
            Some(Small { value, bounded: _ })
        } else {
            None
        }
    }

    pub fn reduced(n: u32) -> Self {
        let value = n % 100;
        // OPEN: discharge the understood remainder/range obligation.
        Small { value, bounded: _ }
    }

    // Rust export: fn value(&self) -> u32. Locus retains the meta contract.
    pub fn value(&self) -> (n: u32) # { bounded: @(n < 100) } {
        self.value # { bounded: self.bounded }
    }

    // A required input proof cannot disappear from a callable Rust signature.
    pub(locus) fn from_proven(value: u32, bounded: @(value < 100)) -> Self {
        Small { value, bounded }
    }
}

// A whole-value replacement is permitted; it establishes its own certificate.
// No mutator exposes &mut value, nor a public mutable field.
pub fn replace_with_99(slot: &mut Small) {
    *slot = Small::reduced(99);
}

pub fn reduce_to_plain(n: u32) -> (out: u32) # { bounded: @(out < 100) } {
    let s = Small::reduced(n);
    let out # { bounded: p } = s.value();
    out # { bounded: p }
}

// The parent proves nothing relating its child to another field, so native code
// can construct/reassign this public field using another valid Small.
pub struct Envelope { pub item: Small }
```

## native/src/lib.rs

```rust
//! Ordinary Rust source. Its exported signatures supply no Locus postconditions.
use sealed_provider::Small;

pub fn reverse_pop<T>(mut xs: Vec<T>) -> Option<T> {
    xs.reverse();
    xs.pop()
}

pub fn replace<T>(slot: &mut T, next: T) -> T {
    std::mem::replace(slot, next)
}

pub fn identity<T>(value: T) -> T {
    value
}

pub fn invoke<T, F: FnOnce() -> T>(f: F) -> T {
    f()
}

pub fn plain_result<F: FnOnce(u32) -> u32>(f: F) -> u32 {
    f(7)
}

pub trait Source {
    type Item;
    fn next_item(&mut self) -> Option<Self::Item>;
}

pub fn associated<S: Source>(mut source: S) -> Option<S::Item> {
    source.next_item()
}

// Named sealed types may be used by an external ordinary Rust crate through
// the exported interface. Locus's own #[unverified] bodies have stricter rules.
pub fn replace_then_panic(slot: &mut Small) {
    *slot = Small::reduced(99);
    panic!("a valid replacement was already installed");
}
```

## client/src/lib.lc

```locus
// Future Locus consumer. Never unfold native_bridge's bodies to fill a proof.
use sealed_provider::Small;
use native_bridge as native;

pub fn storage_round_trip(a: Small, b: Small) -> (n: u32) # {
    bounded: @(n < 100),
} {
    let mut xs = std::vec::Vec::new();
    xs.push(a);
    xs.push(b);
    match native::reverse_pop(xs) {
        Some(x) => {
            let n # { bounded: p } = x.value();
            n # { bounded: p }
        }
        None => 0 # { bounded: _ },
    }
    // The Option discriminant needs a match: native supplies no nonempty fact.
    // No contract says which original Small was selected.
}

pub fn after_native_replacement(mut x: Small, next: Small) -> (n: u32) # {
    bounded: @(n < 100),
} {
    let before = model!(x);
    let old = native::replace(&mut x, next);
    // before remains historical; neither old nor x is related to it by a
    // contract on native::replace. Both are nevertheless valid Small values.
    let n # { bounded: p } = x.value();
    n # { bounded: p }
}

pub fn cell_read(x: Small) -> (n: u32) # { bounded: @(n < 100) } {
    let c = std::cell::Cell::new(x);
    let y = c.get();
    let n # { bounded: p } = y.value();
    n # { bounded: p }
}

pub fn refcell_read(c: &std::cell::RefCell<Small>) -> (n: u32) # {
    bounded: @(n < 100),
} {
    let guard = c.borrow();
    // This is executable method lookup/Deref, not capture running user code.
    let n # { bounded: p } = guard.value();
    n # { bounded: p }
    // Only normal return is promised; borrow may panic.
}

pub fn mutex_read(c: &std::sync::Mutex<Small>) -> (n: u32) # {
    bounded: @(n < 100),
} {
    let guard = match c.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    let n # { bounded: p } = guard.value();
    n # { bounded: p }
    // Poison recovery gives a valid Small; poisoning is not its justification.
}

pub fn callback_with_sealed_capture(x: Small) -> (n: u32) # {
    bounded: @(n < 100),
} {
    let y = native::invoke(move || x);
    let n # { bounded: p } = y.value();
    n # { bounded: p }
    // OPEN: callback/capture boundary elaboration; the capture is sealed.
}

pub fn associated_result<S: native::Source<Item = Small>>(s: S) -> (n: u32) # {
    bounded: @(n < 100),
} {
    match native::associated(s) {
        Some(x) => {
            let n # { bounded: p } = x.value();
            n # { bounded: p }
        }
        None => 0 # { bounded: _ },
    }
}
```

## cases/associated-proof.lc

```locus
// Intended boundary rejection after associated-type normalization.
// An earlier trait-member boundary rejection is also acceptable: the logical
// associated result must never disappear inside ordinary native metadata.
pub fn bad_associated<S: native_bridge::Source<Item = @True>>(source: S) {
    let _ = native_bridge::associated(source);
}
```

## cases/callback-captures-proof.lc

```locus
// Intended boundary rejection: capture contains exposed logical evidence.
pub fn bad_capture(p: @True) {
    native_bridge::invoke(move || { let saved = p; 7u32 });
    // Erasing saved at runtime must not erase the boundary check beforehand.
}
```

## cases/foreign-abi.lc

```locus
// Intended foreign-boundary rejection even though Small is sealed.
use sealed_provider::Small;
pub extern "C" fn foreign_entry(x: Small) -> u32 { x.value() }
```

## cases/forgotten-callback-guarantee.lc

```locus
// Intended proof failure even though the CALLBACK really has the desired law.
pub fn lost_callback_fact() -> (n: u32) # { bounded: @(n < 100) } {
    let n = native_bridge::plain_result(sealed_provider::reduce_to_plain);
    n # { bounded: _ }
    // The native view forgets the callback's output-only meta contract. More
    // fundamentally, plain_result has no contract connecting its return to a
    // callback result. A function with the same Rust signature could ignore
    // the callback and return 500. Returning sealed Small is a different case.
}
```

## cases/loose-proof.lc

```locus
// Intended boundary rejection: exposed logical data by value, not a shared loan.
pub fn loose(n: u32, p: @(n < 100)) {
    let pair = (n, p);
    let _ = native_bridge::identity(pair);
}
```

## cases/plain-callback-not-certified.lc

```locus
// Intended proof failure: a native callback signature carries no meta guarantee.
pub fn bad_result() -> (n: u32) # { bounded: @(n < 100) } {
    let n = native_bridge::plain_result(|_| 500u32);
    n # { bounded: _ }
}
```

## cases/proof-input-export.lc

```locus
// Intended EXPORT rejection: this must be pub(locus), not a native constructor.
use sealed_provider::Small;
pub fn unchecked_export(n: u32, p: @(n < 100)) -> Small {
    Small::from_proven(n, p)
}
```

## cases/public-invariant-field.lc

```locus
// Intended EXPORT rejection: hiding only bounded is insufficient.
pub struct BrokenExport {
    pub value: u32,
    bounded: @(value < 100),
}
```

## cases/stale-value.lc

```locus
// Intended proof failure, not a decided/compiled litmus result.
use sealed_provider::Small;
pub fn stale(mut x: Small, next: Small) {
    let before = model!(x);
    native_bridge::replace(&mut x, next);
    let same: @(x === before) = _;
    // The sealed invariant survives; the old observation is not current.
}
```

## cases/unchecked-default.lc

```locus
// Intended derive failure: Rust's zero/default fields do not establish > 0.
#[derive(Default)]
pub struct Positive {
    value: u32,
    positive: @(value > 0),
}
```
