import itertools
import unittest
from dataclasses import replace

from model import (Atom, Candidate, Certificate, Delegate, EqImpl, Finite,
                   Profile, Registry, ty, unify)


# A hand-authored subset exercised by rust/runtime.rs. Not an extraction of the
# supported toolchain's full fundamental set or standard implementation metadata.
PROFILE = Profile("probe-profile-v1", frozenset({"Box", "Ref", "MutRef", "Pin"}),
                  frozenset({"Local", "Bad", "Float", "Wrapper", "Point", "NativeOnly",
                             "u8", "u16", "Rc"}))
C = ty("?candidate.T")
I = ty("?impl.T")
FALSE = Finite(0)
SAME = Finite(0b1001)
NAN_LIKE = Finite(0b0001)


def registry(candidate, implementations=(), certificates=None, more=None):
    return Registry(PROFILE, tuple(implementations), certificates or {},
                    {candidate.name: candidate, **(more or {})})


class RegistrationTests(unittest.TestCase):
    def test_bad_vs_float(self):
        bad = Candidate("Bad", ty("Bad"), FALSE)
        native = EqImpl("bad:eq", bad.root)
        reg = registry(bad, [native], {native.identity: Certificate(native.identity, FALSE)})
        self.assertFalse(reg.check("Bad")[0])
        # Reading "always false" is still true; the bundle fails reflexivity.
        self.assertTrue(FALSE.partial())
        self.assertTrue(registry(Candidate("Float", ty("Float"), NAN_LIKE)).check("Float")[0])

    def test_generic_wrapper_requires_recorded_prerequisites(self):
        relation = Delegate(C)
        candidate = Candidate("Wrapper", ty("Wrapper", C), relation,
                              (Atom("Bundle", C),))
        native = EqImpl("wrapper:eq", ty("Wrapper", I), (Atom("NativeEq", I),))
        certificates = {native.identity: Certificate(native.identity, relation)}
        self.assertTrue(registry(candidate, [native], certificates).check("Wrapper")[0])
        # Partial laws alone do not acquire the bundle's native-Eq implication.
        weak = replace(candidate, prerequisites=(Atom("Partial", C),))
        ok, errors = registry(weak, [native], certificates).check("Wrapper")
        self.assertFalse(ok)
        self.assertIn("reflexivity", errors[0])

    def test_derive_is_not_its_own_certificate(self):
        candidate = Candidate("Point", ty("Point"), SAME)
        native = EqImpl("point:derived:eq", candidate.root)
        self.assertFalse(registry(candidate, [native]).check("Point")[0])
        cert = Certificate(native.identity, SAME)
        self.assertTrue(registry(candidate, [native], {native.identity: cert}).check("Point")[0])

    def test_native_only_is_not_a_rejected_rust_program(self):
        candidate = Candidate("NativeOnly", ty("NativeOnly"), SAME)
        native = EqImpl("native-only:eq", candidate.root)
        ok, errors = registry(candidate, [native]).check("NativeOnly")
        self.assertFalse(ok)
        self.assertIn("missing Eq law certificate", errors[0])
        # Rust acceptance is independently tested in runtime.rs, not by this model.

    def test_fundamental_paths_are_all_obligations(self):
        root = ty("Local")
        candidate = Candidate("Local", root, FALSE)
        targets = [ty("Box", root), ty("Ref", root), ty("MutRef", root),
                   ty("Box", ty("Box", root)), ty("Pin", ty("Box", root))]
        for target in targets:
            with self.subTest(target=str(target)):
                native = EqImpl("downstream:eq:" + str(target), target)
                cert = Certificate(native.identity, FALSE)
                reg = registry(candidate, [native], {native.identity: cert})
                ok, errors = reg.check("Local")
                self.assertFalse(ok)
                self.assertIn(str(target), errors[0])

    def test_specialized_eq_withholds_family_not_specific_other_instance(self):
        candidate = Candidate("Local-family", ty("Local", C), FALSE)
        native = EqImpl("downstream:box-local-u8:eq", ty("Box", ty("Local", ty("u8"))))
        certs = {native.identity: Certificate(native.identity, FALSE)}
        self.assertFalse(registry(candidate, [native], certs).check(candidate.name)[0])
        byte = replace(candidate, root=ty("Local", ty("u8")))
        wide = replace(candidate, root=ty("Local", ty("u16")))
        self.assertFalse(registry(byte, [native], certs).check(byte.name)[0])
        self.assertTrue(registry(wide, [native], certs).check(wide.name)[0])

    def test_certificate_cannot_add_its_own_assumptions(self):
        candidate = Candidate("Local", ty("Local", C), SAME)
        native = EqImpl("local:eq", ty("Local", I))
        cert = Certificate(native.identity, SAME, (Atom("Bundle", C),))
        ok, errors = registry(candidate, [native], {native.identity: cert}).check("Local")
        self.assertFalse(ok)
        self.assertIn("unjustified", errors[0])
        strengthened = replace(candidate, prerequisites=(Atom("Bundle", C),))
        self.assertTrue(registry(strengthened, [native], {native.identity: cert}).check("Local")[0])

    def test_exact_certificate_identity_and_relation(self):
        candidate = Candidate("Local", ty("Local"), SAME)
        native = EqImpl("local:eq", candidate.root)
        for cert in [Certificate("different-impl", SAME), Certificate(native.identity, FALSE)]:
            with self.subTest(cert=cert):
                self.assertFalse(registry(candidate, [native], {native.identity: cert}).check("Local")[0])

    def test_no_self_justifying_dependency_cycle(self):
        a = Candidate("a", ty("Local"), SAME, dependencies=("b",))
        b = Candidate("b", ty("Point"), SAME, dependencies=("a",))
        ok, errors = registry(a, more={"b": b}).check("a")
        self.assertFalse(ok)
        self.assertIn("a -> b -> a", errors[0])
        self.assertTrue(registry(a, more={"b": replace(b, dependencies=())}).check("a")[0])

    def test_import_invalidated_by_downstream_eq(self):
        candidate = Candidate("Local", ty("Local"), FALSE)
        old = registry(candidate)
        artifact = old.publish("Local")
        self.assertTrue(old.import_artifact(artifact)[0])
        native = EqImpl("downstream:box:eq", ty("Box", candidate.root))
        new = registry(candidate, [native])
        with self.assertRaisesRegex(ValueError, "recheck"):
            new.import_artifact(artifact)
        self.assertFalse(new.check("Local")[0])

    def test_import_invalidated_by_toolchain_or_prerequisite_change(self):
        candidate = Candidate("Local", ty("Local", C), SAME)
        old = registry(candidate)
        artifact = old.publish("Local")
        changed = registry(candidate)
        changed.profile = replace(PROFILE, toolchain="probe-profile-v2")
        with self.assertRaises(ValueError):
            changed.import_artifact(artifact)
        changed = registry(replace(candidate, prerequisites=(Atom("Bundle", C),)))
        with self.assertRaises(ValueError):
            changed.import_artifact(artifact)

    def test_missing_metadata_fails_closed(self):
        candidate = Candidate("Local", ty("Local"), SAME)
        native = EqImpl("unknown:eq", ty("UnknownWrapper", candidate.root))
        ok, errors = registry(candidate, [native]).check("Local")
        self.assertFalse(ok)
        self.assertIn("missing constructor metadata", errors[0])
        # A real extractor/solver is still needed for standard root-variable blankets.
        native = EqImpl("blanket:eq", ty("Box", I), (Atom("NativeEq", I),))
        ok, errors = registry(candidate, [native]).check("Local")
        self.assertFalse(ok)
        self.assertIn("outside this experiment", errors[0])

    def test_nonfundamental_constructor_stops_root_search(self):
        candidate = Candidate("Local", ty("Local"), FALSE)
        # An Eq on Rc<Local> belongs to a different family; the real downstream
        # attempt also fails orphan checking in rust/cases/nonfundamental_orphan.rs.
        native = EqImpl("rc:eq", ty("Rc", candidate.root))
        self.assertTrue(registry(candidate, [native]).check("Local")[0])

    def test_foreign_certificates_have_no_bypass(self):
        candidate = Candidate("ForeignAdapter", ty("Bad"), FALSE)
        native = EqImpl("foreign-crate:bad:eq", candidate.root)
        cert = Certificate(native.identity, FALSE)
        self.assertFalse(registry(candidate, [native], {native.identity: cert}).check(candidate.name)[0])

    def test_all_finite_relations_against_independent_shortcut_oracle(self):
        # 16 relations, with and without native Eq. Compute requirements directly
        # from pairs, not from model.proves or Finite's law-checking helpers.
        for mask, native_present in itertools.product(range(16), [False, True]):
            pairs = {(a, b) for a in range(2) for b in range(2) if mask >> (2*a+b) & 1}
            symmetric = {(b, a) for a, b in pairs} == pairs
            composed = {(a, c) for a, b in pairs for b2, c in pairs if b == b2}
            partial = symmetric and composed <= pairs
            # Rc shortcut returns true for the same allocation. A runtime payload
            # at either abstract value must therefore relate to itself.
            dispatch_matches = all((True if native_present else (a, a) in pairs)
                                   == ((a, a) in pairs) for a in range(2))
            candidate = Candidate("Local", ty("Local"), Finite(mask))
            native = EqImpl("local:eq", candidate.root)
            reg = registry(candidate, [native] if native_present else [],
                           {native.identity: Certificate(native.identity, candidate.relation)})
            with self.subTest(mask=mask, native=native_present):
                self.assertEqual(reg.check("Local")[0], partial and dispatch_matches)

    def test_symbolic_overlap_against_ground_enumeration(self):
        # Independent finite expansion checks generic-family matching, including
        # repeated variables and incompatible concrete instances.
        atoms = [ty("u8"), ty("u16")]
        left = [ty("Local", C), ty("Local", ty("u8")), ty("Local", C, C)]
        right = [ty("Local", I), ty("Local", ty("u16")),
                 ty("Local", ty("u8"), ty("u16")), ty("Local", I, I)]

        def ground(t, var, value):
            return value if t == var else ty(t.name, *(ground(a, var, value) for a in t.args))

        for a, b in itertools.product(left, right):
            concrete_overlap = any(ground(a, C, x) == ground(b, I, y)
                                   for x, y in itertools.product(atoms, repeat=2))
            self.assertEqual(unify(a, b) is not None, concrete_overlap)
        self.assertIsNone(unify(C, ty("Local", C)))  # occurs check


if __name__ == "__main__":
    unittest.main()
