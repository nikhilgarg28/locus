# Permissions and resources

Proposed by [RFC 0009](../design/rfcs/0009-permissions-and-resources.md).
These rules describe the generic token core. Memory/IO bridges, multi-loan
restoration and owner dismantling are not specified by this chapter. Their
contracts and trust entries must be accepted before implementation.

## Values and laws

r[resources.tokens]
`Perm<R>` for `R: Resource` is a runtime, non-`Copy`, non-`Clone`, zero-sized
token with private logical instance and description fields. Only the designated
core can construct tokens. A move transfers the token; abandonment is allowed
and does not promise physical cleanup. Shared references may alias one token;
two owned inputs or two simultaneous mutable borrows require distinct holdings.
A snapshot or copied description confers no authority and cannot reconstruct a
token. Tokens use ordinary runtime parameters/results, never the meta channel.
The free logical observers `location(Snap<Perm<R>>) -> Loc` and
`held(Snap<Perm<R>>) -> R` expose only the instance and description. Existing
logical-data boundary and export rules apply unchanged, including to `R` in
the token's type arguments.

r[resources.algebra]
A `Resource` supplies logical `empty`, `join` and `valid`, with checked laws:
`join(a,empty) === a`, commutativity, associativity, `valid(empty)`, and
`valid(join(a,b)) ==> valid(a)`. The equations hold on all descriptions,
including invalid ones, and use intrinsic sameness. Join is total. Each
instance's live holdings, including protected bridge holdings, have a valid
combined description. A reference to an existing token adds no holding. A
description or proof is not a holding. No conclusion that separately valid
pieces compose validly follows from these laws.

## Transitions

r[resources.transforms]
The designated core provides `create`, `split`, `join` and `update` with the
declarations below. Creation uses an instance fresh over the entire creation
history, not an address or `mint` result. It is a runtime operation with a
logical effect, not a pure logic call. Splitting consumes one holding and
replaces it by two whose join is exactly the old piece. Joining consumes two
holdings at the same instance. Updating consumes a holding and replaces it at
that instance only with a proof preserving validity against every frame.
These operations preserve the live-holdings invariant, but perform no physical
memory or IO operation. Token descriptions stay fixed through shared access.
Abandonment removes a holding without allowing its later reuse. Protected
physical correspondence cannot be altered by a generic client update.

```rust prose foundational library declarations; bodies require RFC 0009's proposed trust
pub logic fn permits_update<R: Resource>(old: R, new: R) -> Prop {
    forall |frame: R| R::valid(R::join(old,frame)) ==> R::valid(R::join(new,frame))
}
pub fn create<R: Resource>(piece: R, valid: @R::valid(piece)) -> (p: Perm<R>) # {
    description: @(held(snap!(p)) === piece),
};
pub fn split<R: Resource>(p: Perm<R>, a: R, b: R,
    parts: @(held(snap!(p)) === R::join(a,b))) -> (left: Perm<R>, right: Perm<R>) # {
    instance: @(location(snap!(left)) === location(snap!(p))
             && location(snap!(right)) === location(snap!(p))),
    pieces: @(held(snap!(left)) === a && held(snap!(right)) === b),
};
pub fn join<R: Resource>(a: Perm<R>, b: Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) -> (p: Perm<R>) # {
    instance: @(location(snap!(p)) === location(snap!(a))),
    piece: @(held(snap!(p)) === R::join(held(snap!(a)),held(snap!(b)))),
};
pub fn update<R: Resource>(p: Perm<R>, next: R,
    allowed: @permits_update(held(snap!(p)),next)) -> (q: Perm<R>) # {
    instance: @(location(snap!(q)) === location(snap!(p))),
    piece: @(held(snap!(q)) === next),
};
```

Each occurrence of an input in these result propositions names its entry
observation, including consumed inputs. Freshness is a semantic invariant;
`create` does not export an unrestricted inequality theorem about arbitrary
logical identities. Returning equal descriptions from two calls is not
returning the same authority.

## Validation

r[resources.validation]
Validation requires actual live tokens of one instance. `validate_owned` takes
and returns two owned tokens unchanged and proves their pieces compatible.
`validate_exclusive` takes two mutable references, changes neither referent,
and proves compatibility. `validate_shared` takes two shared references and
proves only compatibility OR sameness of their entry descriptions. This allows
aliasing and neither tests identities at runtime nor reveals whether operands
alias. A saved snapshot alone is not a validation operand. Neither equal
descriptions nor pairwise compatibility establishes distinctness or arbitrary
n-way compatibility.

```rust prose foundational library declarations; proof inputs are ordinary explicit arguments
pub fn validate_owned<R: Resource>(a: Perm<R>, b: Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b))))
    -> (aa: Perm<R>, bb: Perm<R>) # {
    unchanged: @(snap!(aa) === snap!(a) && snap!(bb) === snap!(b)),
    compatible: @R::valid(R::join(held(snap!(a)),held(snap!(b)))),
};
pub fn validate_exclusive<R: Resource>(a: &mut Perm<R>, b: &mut Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) # {
    compatible: @R::valid(R::join(held(snap!(a)),held(snap!(b)))),
    unchanged: @(snap!(final!(a)) === snap!(a) && snap!(final!(b)) === snap!(b)),
};
pub fn validate_shared<R: Resource>(a: &Perm<R>, b: &Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) # {
    compatible_or_same: @(R::valid(R::join(held(snap!(a)),held(snap!(b))))
                        || held(snap!(a)) === held(snap!(b))),
};
```

The sameness branch is required: one exclusive token passed twice need not
compose with itself. Distinct constructor descriptions in the arena example
refute that branch; a resource-specific lemma then derives its bound. That
argument still needs the same-instance premise.
