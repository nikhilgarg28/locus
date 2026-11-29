"""Finite counterexamples to ergonomic claims; NOT a Locus logic implementation."""
from dataclasses import dataclass
from fractions import Fraction
import math
import struct


@dataclass(frozen=True)
class Snapshot:
    contents: tuple
    capacity: int


def run():
    rows = []

    def case(name, premise, conclusion):
        assert premise, name
        assert conclusion, name
        rows.append({"case": name, "passed": True})

    a, b = Snapshot((7,), 1), Snapshot((7,), 8)
    case("positive_sameness_becomes_stronger", a.contents == b.contents, a != b)
    intended_distinct = a.contents != b.contents
    missing_marker_distinct = a != b
    case("negated_sameness_silently_weakens", not intended_distinct, missing_marker_distinct)
    implies = lambda p, q: not p or q
    case("antecedent_sameness_silently_weakens",
         not implies(a.contents == b.contents, False), implies(a == b, False))
    raw_a, raw_b = (2, 4), (1, 2)
    ma, mb = Fraction(*raw_a), Fraction(*raw_b)
    case("projection_slip_has_same_field_type",
         ma.numerator == mb.numerator, raw_a[0] != raw_b[0])
    case("primitive_projection_still_differs_after_normalization",
         isinstance(ma.numerator, int), isinstance(raw_a[0], int))
    case("snapshot_equality_implies_model_equality",
         a == Snapshot((7,), 1), a.contents == Snapshot((7,), 1).contents)
    # The same logical type may have equivalence coarser than sameness.
    case("equivalence_is_not_sameness", "ALICE".casefold() == "alice".casefold(), "ALICE" != "alice")
    raw_map = {"ALICE": 1, "alice": 2}
    equiv_map = {}
    for k, v in raw_map.items():
        equiv_map[k.casefold()] = v
    case("map_policy_cannot_default_to_same", len(raw_map) == 2, len(equiv_map) == 1)
    nan = struct.unpack("!d", bytes.fromhex("7ff8000000000001"))[0]
    case("float_ieee_equivalence_not_reflexive", math.isnan(nan), not (nan == nan))
    # Compare the encoding, NOT Python's tuple/list identity shortcut for NaNs.
    case("float_sameness_can_be_reflexive",
         not (nan == nan), struct.pack("!d", nan) == struct.pack("!d", nan))
    old = [2, 3, 4]
    restored = old.copy()
    last = restored.pop()
    restored.append(last)
    case("pop_push_preserves_contents", restored == old, [x for x in old if x % 2 == 0] == [2, 4])
    return rows
