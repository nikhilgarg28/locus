# Locked resources: annotated Locus programs

These are unverified candidate sources, reproduced from the future crate. The
comments distinguish bodies, open proofs, proposed contracts and intended
rejections. Rust test results do not check any of these programs. See
[README.md](README.md) for the gates and the independent spike report.

## src/lib.lc

```locus
// Future workload only. No parser, logical checker or kernel has checked it.
pub mod bounds;
pub mod state;
pub mod bridge;
pub mod clients;
```

## src/bounds.lc

```locus
use locus::{Nat, Maybe, Resource};

// Descriptions are pure, explicit values. There is no global current(instance).
pub logic enum Bounds {
    Conflict,
    Defined { exact: Maybe<Nat>, lower: Nat },
}
pub logic fn auth(n: Nat) -> Bounds {
    Bounds::Defined { exact: Maybe::Some(n), lower: 0 }
}
pub logic fn lower(n: Nat) -> Bounds {
    Bounds::Defined { exact: Maybe::None, lower: n }
}
logic fn max(a: Nat, b: Nat) -> Nat { if a <= b { b } else { a } }

impl Resource for Bounds {
    logic fn empty() -> Self { lower(0) }
    logic fn join(a: Self, b: Self) -> Self {
        match (a, b) {
            (Self::Conflict, _) | (_, Self::Conflict) => Self::Conflict,
            (Self::Defined { exact: Maybe::Some(_), lower: _ },
             Self::Defined { exact: Maybe::Some(_), lower: _ }) => Self::Conflict,
            (Self::Defined { exact: Maybe::Some(n), lower: x },
             Self::Defined { exact: Maybe::None, lower: y }) =>
                Self::Defined { exact: Maybe::Some(n), lower: max(x, y) },
            (Self::Defined { exact: Maybe::None, lower: x },
             Self::Defined { exact: Maybe::Some(n), lower: y }) =>
                Self::Defined { exact: Maybe::Some(n), lower: max(x, y) },
            (Self::Defined { exact: Maybe::None, lower: x },
             Self::Defined { exact: Maybe::None, lower: y }) => lower(max(x, y)),
        }
    }
    logic fn valid(a: Self) -> Prop {
        match a {
            Self::Conflict => false,
            Self::Defined { exact: Maybe::None, lower: _ } => true,
            Self::Defined { exact: Maybe::Some(n), lower: k } => k <= n,
        }
    }
    // OPEN kernel proofs over ALL descriptions, not merely the Rust finite set.
    logic fn unit(a: Self) -> @(Self::join(a, Self::empty()) === a) { _ }
    logic fn comm(a: Self, b: Self) -> @(Self::join(a,b) === Self::join(b,a)) { _ }
    logic fn assoc(a: Self, b: Self, c: Self)
        -> @(Self::join(Self::join(a,b),c) === Self::join(a,Self::join(b,c))) { _ }
    logic fn valid_empty() -> @Self::valid(Self::empty()) { _ }
    logic fn valid_part(a: Self, b: Self, p: @Self::valid(Self::join(a,b)))
        -> @Self::valid(a) { _ }
}

pub logic fn update_allowed(a: Bounds, b: Bounds) -> Prop {
    forall |frame: Bounds| Bounds::valid(Bounds::join(a,frame))
        ==> Bounds::valid(Bounds::join(b,frame))
}

// Authority can grow while clients keep their lower fragments.
pub logic fn grow_and_issue(n: Nat, m: Nat, k: Nat,
    grows: @(n <= m), bounded: @(k <= m))
    -> @update_allowed(auth(n), Bounds::join(auth(m), lower(k))) { _ }

// A client may weaken a fragment without acquiring the authority's mutex.
pub logic fn weaken(k: Nat, j: Nat, smaller: @(j <= k))
    -> @update_allowed(lower(k), lower(j)) { _ }

pub logic fn bound_from_shared(n: Nat, k: Nat,
    evidence: @(Bounds::valid(Bounds::join(auth(n),lower(k))) || auth(n) === lower(k)))
    -> @(k <= n) {
    // OPEN: constructors distinguish Some from None, eliminating sameness;
    // unfold validity of their join to obtain the numerical bound.
    _
}
```

## src/state.lc

```locus
use crate::bounds::{Bounds, auth as authority_piece, lower, grow_and_issue, bound_from_shared};
use locus::{Nat, Resource};
use locus::permissions::{Perm, create, held, location, update_in_place, split_off, validate_shared};
// Proposed bound-free memory owner. Its base shape is available without T's
// snapshot. This import denotes an unimplemented library bridge, not an axiom.
use locus::memory::{Buffer, length};

pub struct Handle {
    index: usize,
    token: Perm<Bounds>,
    covered: @(held(snap!(token)) === lower(index + 1)),
}

pub struct BufferState<T> {
    items: Buffer<T>,
    auth: Perm<Bounds>,
    ready: bool,
    shape: @(held(snap!(auth)) === authority_piece(length(snap!(items.shape)))),
}
// No Model/Snapshot bound on the runtime type. Shape-only observation of the
// protected buffer field is a preexisting memory-bridge elaboration gate.
// The generic counter resource is distinct from the buffer's physical memory
// authority. The proof field ties them; a counter token alone cannot read memory.

impl<T> BufferState<T> {
    pub fn new() -> Self {
        let items = Buffer::new(); // base contract: length(shape) === 0
        let auth = create(authority_piece(0), _);
        Self { items, auth, ready: false, shape: _ }
    }

    pub fn append(&mut self, value: T) -> (h: Handle) # {
        belongs: @(location(snap!(h.token)) === location(snap!(final!(self).auth))),
        same_instance: @(location(snap!(final!(self).auth)) === location(snap!(self.auth))),
    } {
        let old_shape = snap!(self.items.shape);
        let previous = self.shape;
        let h = edit!(self => fields {
            let index = fields.items.len(); // base fact index === length(old_shape)
            fields.items.push(value);       // base fact new length === index + 1
            let n = logic! { index + 1 };
            let combined = logic! { Bounds::join(authority_piece(n), lower(n)) };
            let allowed = logic! { grow_and_issue(length(old_shape), n, n, _, _) };
            update_in_place(&mut fields.auth, combined, allowed);
            let token = split_off(&mut fields.auth, authority_piece(n), lower(n), _);
            let h = Handle { index, token, covered: _ };
            h # { shape: _ }
        });
        // OPEN proof completion: the primitive contracts preserve instance;
        // edit closes shape without reading the suspended owner's proof field.
        h # { belongs: _, same_instance: _ }
    }

    pub(locus) fn read<'a>(&'a self, h: &Handle,
        belongs: @(location(snap!(h.token)) === location(snap!(self.auth)))) -> &'a T {
        let () # { compatible_or_same: compatible } =
            validate_shared(&self.auth, &h.token, belongs);
        let in_range = logic! {
            bound_from_shared(length(snap!(self.items.shape)), model!(h.index) + 1, compatible)
        };
        self.items.get(h.index, _) // use h.covered, self.shape and in_range
    }

    pub fn set_ready(&mut self) { self.ready = true; }
    pub fn is_ready(&self) -> (r: bool) # { agrees: @(r === model!(self.ready)) } {
        self.ready # { agrees: _ }
    }
}

// Send is a physical/library obligation, not inferred from logical erasure.
// Target: BufferState<T>: Send when T: Send; mutex sharing needs no T: Sync.
// No unsafe Send/Sync declaration is smuggled into this unverified workload.
```

## src/bridge.lc

```locus
// PROPOSED CONTRACT SCHEMAS. No active trusted implementation is declared.
use std::sync::{Mutex, MutexGuard, Condvar, LockResult, TryLockResult};
use locus::StableSnapshot;

// These names stand for adapters/certificates on actual standard operations.
// Runtime signatures need no observation bounds. Success owns the native lock;
// poison carries an equally valid S behind a held guard. Guard access, release,
// memory visibility and ownership transfer need explicit library justification.
pub fn lock<'a, S>(m: &'a Mutex<S>) -> LockResult<MutexGuard<'a,S>>;
pub fn try_lock<'a, S>(m: &'a Mutex<S>) -> TryLockResult<MutexGuard<'a,S>>;
pub fn wait<'a, S>(cv: &Condvar, g: MutexGuard<'a,S>) -> LockResult<MutexGuard<'a,S>>;

// wait releases, permits interference, then reacquires. It exports no equation
// connecting the incoming payload snapshot to the outgoing one, and no ready
// condition. Err(PoisonError) also carries a reacquired valid guard. Using one
// Condvar with unrelated mutexes is not silently certified.

pub fn project<'b, 'lock, S: StableSnapshot>(g: &'b MutexGuard<'lock,S>) -> (s: &'b S) # {
    entry: @(snap!(s) === snap!(g)),
};
pub fn project_mut<'b, 'lock, S: StableSnapshot>(g: &'b mut MutexGuard<'lock,S>)
    -> (s: &'b mut S) # {
    entry: @(snap!(s) === snap!(g)),
    exit: @(snap!(final!(s)) === snap!(final!(g))),
};
// These model the actual Deref/DerefMut calls. Capturing a designated guard
// itself executes neither call. An owning guard is NOT a valid final! operand;
// the parameter g above is a mutable-reference binding with a specific loan.

pub fn recover<S>(error: std::sync::PoisonError<S>) -> S;
// The generic poison container returns the S it carries; it proves no arbitrary
// invariant. Validity follows from S's type and the agreed mutation boundaries.

// Still required: native base views of project/project_mut for any S, conditional
// evidence registration, guard capture/footprint metadata, whole cleanup effects,
// owned get_mut/into_inner contracts, and sequential/concurrent adequacy.
// Std MutexGuard stays !Send; Mutex<S> is Send+Sync when S: Send.
```

## src/clients.lc

```locus
use crate::state::BufferState;
use crate::bridge::{lock, wait, project, project_mut, recover};
use std::sync::{Mutex, MutexGuard, Condvar};

// No current(mutex) logical oracle. Observation is obtained only through actual
// guarded access. This client uses u32 so the candidate observation bounds apply.
pub fn produce(m: &Mutex<BufferState<u32>>, cv: &Condvar) {
    let mut guard = match lock(m) { Ok(g) => g, Err(e) => recover(e) };
    let state = project_mut(&mut guard);
    let h = state.append(7);
    state.set_ready();
    cv.notify_all();
    // No await and no new invariant-opening protocol. The named state's loan
    // ends before guard cleanup. Notification does not itself unlock the mutex.
}

pub fn wait_until_ready<'a>(m: &'a Mutex<BufferState<u32>>, cv: &Condvar)
    -> MutexGuard<'a,BufferState<u32>> {
    let mut guard = match lock(m) { Ok(g) => g, Err(e) => recover(e) };
    while !project(&guard).is_ready() {
        // The old guard is CONSUMED. All payload reborrows must have ended.
        // Current-content facts are reconsidered, even though the variable is
        // named guard again. The loop owns a valid State, not a fixed snapshot.
        guard = match wait(cv, guard) { Ok(g) => g, Err(e) => recover(e) };
    }
    guard
    // OPEN: completing a proof-bearing result requires the exact loop/guard
    // contracts and mutation footprints. There is no termination/fairness claim.
}

pub fn validated_read_in_one_section(m: &Mutex<BufferState<u32>>) -> u32 {
    let mut guard = match lock(m) { Ok(g) => g, Err(e) => recover(e) };
    let state = project_mut(&mut guard);
    let h # { belongs: b } = state.append(11);
    *state.read(&h, b)
    // The bound proves safe access. It does NOT by itself prove this equals 11:
    // that needs the buffer's separate typed content contract. The source keeps
    // that distinction visible rather than silently strengthening an index fact.
}
```

## cases/threaded-driver.open.lc

```locus
// OPEN WORKLOAD: closure/spawn/join contracts and cross-thread resource adequacy
// do not yet exist. Ordinary Rust execution is tested in the independent spike.
use crate::state::BufferState;
use crate::clients::{produce, wait_until_ready};
use std::sync::{Arc, Mutex, Condvar};

fn run() {
    let state = Arc::new(Mutex::new(BufferState::<u32>::new()));
    let cv = Arc::new(Condvar::new());
    std::thread::scope(|scope| {
        let state2 = Arc::clone(&state);
        let cv2 = Arc::clone(&cv);
        scope.spawn(move || produce(state2.as_ref(), cv2.as_ref()));
        let guard = wait_until_ready(state.as_ref(), cv.as_ref());
        drop(guard);
    });
}
```

## cases/rejections.lc

```locus
// Intended proof-rejection obligations; NOT decided litmus/compiler outcomes.
// 1. update_in_place(auth(n), auth(n-1), _) with a possible lower(n) frame:
//    owning the mutex does not establish a frame-preserving shrink.
// 2. A fragment from another State passed as its read credential:
//    equal lengths do not establish equal resource instances.
// 3. Reuse the old payload snapshot after Condvar::wait:
//    another thread can have changed it before reacquisition.
// 4. Expose the incomplete whole BufferState inside edit or let an unwind escape
//    and recover a violated shape proof through PoisonError::into_inner.
// 5. Use an aliased authority twice to infer valid(join(auth,auth)):
//    shared validation's sameness branch cannot be discarded.
// 6. Mark every Perm<R> Send/Sync because the runtime representation is a ZST:
//    erased payload/physical access constraints must still be retained.
```
