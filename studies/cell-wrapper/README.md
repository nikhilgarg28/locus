# Permissioned Cell: candidate stdlib workload

This is the proposed `locus::cell::Cell` API and its clients, kept in future crate
form so a Locus compiler can eventually check it. **It is not a working or
verified stdlib crate.** Cargo cannot compile `.lc`, and `locus::cell_bridge`
does not exist. No source here depends on executable spike code.

The [independent Rust experiment](../../spikes/cell-wrapper/REPORT.md) tests the
ownership/runtime design with a scoped brand. That brand is deliberately not
presented as an erasure of this first-class, proof-dependent Locus API.

## Source map

- [bridge.lc](src/bridge.lc): proposed primitive signatures and the explicit
  frozen-content observer. No active trusted implementation.
- [cell.lc](src/cell.lc): forwarding wrapper bodies, refined contracts, and a
  `set` implemented by replacing and dropping the returned old value.
- [clients.lc](src/clients.lc): shared-alias last-write reasoning, historical
  observations, generic unobserved replacement, and exact observed replacement.
- [cases/](cases/): intended rejection workloads, not decided litmus outcomes.
- [PROGRAMS.md](PROGRAMS.md): all annotated `.lc` sources in one reading packet.

## The API

| Operation | Runtime authority | Additional content evidence |
|---|---|---|
| `new(x)` | Returns `(Cell<T>, CellPermit<T>)` | Under `StableSnapshot`, permission describes `snap!(x)` |
| `get(&self, &p, binding)` | Shared matching permission; `T: Copy` | Result equals current frozen content |
| `replace(&self, &mut p, x, binding)` | Exclusive matching permission | Returns previous content and installs `snap!(x)` |
| `set(&self, &mut p, x, binding)` | Same as replace | Base convenience method; no separate typed contract in this workload |
| `into_inner(self, p, binding)` | Consumes cell and permission | Returns current content |

The instance proof is written explicitly because meta inputs are not adopted.
Proof search may fill `_`; it does not make this requirement disappear from the
native checking context or ordinary Rust export restrictions. The permission is
a runtime non-`Copy` ZST. Only the facts about it travel through meta results.

## What remains to check

1. **Physical bridge and joint consistency.** Actual std Cell storage must agree
   with the protected authority and exclusive fragment on every access. No
   ordinary module may fabricate a current-content certificate. Payloads can
   contain logical functions; there must be no global instance-to-content lookup.
2. **Conditional storage/evidence.** The same `Cell<T>` and runtime methods exist
   for every Rust T. Its permission gets explicit typed content only under the
   observation bound. The refinement source needs real native and refined checks.
3. **Protected base projections.** The library can mention the private immutable
   instance fields in signatures. Observing one field, including a final field,
   must not require a snapshot of the entire conditional permission. Clients
   should forward constructor/operation evidence without naming those fields.
4. **Proof completion.** The holes in clients need actual constructor-injectivity,
   congruence and endpoint rewriting. They are not assessed as accepted programs.
5. **Export.** Do not export a proof-dependent get/replace by simply erasing its
   identity input. The scoped Rust brand in the spike is one different API that
   makes instance checking native; it restricts what can escape the constructor.

No Model bound is required by the container. Exact content contracts use
snapshots; models can be obtained from those observations explicitly. A Cell's
own snapshot never reveals the changing payload hidden behind its barrier.
Do not add a pure `view(cell)` that reads current storage.

Persistent contents initially require `T: StableSnapshot`. Supporting momentary
observations of unstable external objects, returned loans, dynamically acquired
permissions, RefCell, Mutex, and synchronization are outside this workload.

Run `python3 studies/check_layout.py` to check paths and module wiring only.
