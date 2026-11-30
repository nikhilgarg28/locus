# Complete movement and collection contracts

- **Kind:** design
- **Status:** open
- **Blocks:** I18a result/state completeness and I18b movement contracts; B-tree and hash-table helper proofs

## Agreed direction

The owner agreed to preserve facts through exported library contracts using the
existing meta-result/refinement machinery. Start with mem::replace, then swap
and take, and apply the same discipline to collection helpers. Runtime bodies
remain opaque to callers. This is library specification and proof work; no new
capture mechanism or runtime unfolding is proposed.

An operation must describe both its returned value and the state it changes
where its intended clients need both. Validity of each value alone does not
connect a removed child to the B-tree entry from which it came, or an old map
value to the overwritten entry.

## First contracts

For `let old = mem::replace(&mut slot, new)`, export two named meta proofs:

- the returned old value has the snapshot of slot before replacement;
- the updated slot has the snapshot of the incoming new value.

Use distinct captured input, result and final-place versions. Exact movement
equations use snapshot sameness, not runtime PartialEq or merely model equality.
Model equations follow by applying the model function where available. Snapshot
sameness describes the designated observation; it does not reveal erased
payloads or by itself transfer resource authority or establish pointer identity.

Keep the native operation and its existing bounds unchanged. Observation
requirements belong to its certified contract, not the runtime type or all
callers. Exact bounds, capture/readability and framing premises must be checked
before publishing a signature; Snapshot availability alone must not be mistaken
for stability of an abstract external observation.

For swap, export both exchanged observations. For take, relate the old value
and the replacement actually supplied by Default. Do not assume Default means
zero, empty, or even a deterministic model. Its call may have effects or panic;
use its available contract and ordinary framing. No success certificate follows
from an unwind. None of these operations adds a Clone requirement.

Snapshot equations also do not override Rust's loan tracking. Movement of values
containing mutable references must respect the existing target/endpoint rules;
equal current referent observations do not establish identical loan identities.

## Collection and helper coverage

- pop: the removed element and remaining sequence, including the empty case;
- map insertion/removal: the old returned value and resulting map, plus the
  already-adopted retained-key convention where the API exposes representatives;
- B-tree extraction/reinsertion: the child/entry relationship and representation
  facts needed by the next helper;
- hash-table probing/rehashing: reachability, placement, counts and entry facts,
  beyond the public abstract map alone;
- quantified facts: old/final versions and explicit transport through the
  equations actually supplied, rather than expecting an arithmetic proof hole
  to rewrite arbitrary quantified propositions.

Validate a client that uses both result and state equations. Include a weaker
helper contract as a negative control: the client must not recover its missing
relation by unfolding the helper's runtime body. Include moved non-Copy values,
model-preserving but snapshot-changing values, reference-containing values and
conditional observation bounds. Establish each library bridge/proof through
the existing review and trust process; this issue activates no assumed law.

## Diagnostics and remaining work

I18c is tracked in [proof debugging](proof-debugging.md#helper-contract-diagnostics-i18c).
Keep that tooling question distinct from supplying the missing library facts.
Exact signatures, checked library bodies or justified native adapters, and
mechanical client proofs remain open here. The previous Rust mirrors do not
establish Locus contract acceptance. I18c's first-version reporting scope is
settled; its concrete interfaces and implementation remain open.

## Log

### 2026-11-29, owner agrees to I18 direction

After I17, the owner agreed with starting I18 at mem::replace, giving movement
operations snapshot-level named meta proofs, keeping native interfaces usable
without observation bounds, and carrying result/state facts through collection
helpers:

> Yep I tend to agree

Record the direction while retaining exact contracts and proof validation.
Track helper-contract diagnostics separately without treating this agreement
as adoption of a diagnostic syntax or implementation. No normative rule,
decided example or active trust entry changes.

### 2026-11-29, I18c first-version direction settled

The owner accepted the broader diagnostic direction. Keep its implementation
in proof-debugging and retain the movement/helper contract obligations here.
The design discussion can move on without treating Rust tests as checked Locus
proofs or scheduling another policy spike.
