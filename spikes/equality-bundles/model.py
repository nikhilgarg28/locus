"""A finite proof/registration experiment, NOT a Locus or Rust trait checker.

Input metadata and designated forwarding of wrapper equality are assumptions.
Only unary fundamental wrappers and first-order nominal type patterns are modeled.
The tiny proof language checks finite relations or delegates under explicit facts.
"""
from dataclasses import dataclass
import hashlib
import json


@dataclass(frozen=True)
class Type:
    name: str
    args: tuple = ()

    @property
    def variable(self):
        return self.name.startswith("?")

    def __str__(self):
        return self.name + ("<" + ",".join(map(str, self.args)) + ">" if self.args else "")


def ty(name, *args):
    return Type(name, args)


def subst(t, env):
    if t.variable and t in env:
        return subst(env[t], env)
    return Type(t.name, tuple(subst(a, env) for a in t.args))


def occurs(v, t):
    return v == t or any(occurs(v, a) for a in t.args)


def unify(a, b):
    env, todo = {}, [(a, b)]
    while todo:
        a, b = (subst(t, env) for t in todo.pop())
        if a == b:
            continue
        if a.variable or b.variable:
            if not a.variable:
                a, b = b, a
            if occurs(a, b):
                return None
            env[a] = b
        elif a.name != b.name or len(a.args) != len(b.args):
            return None
        else:
            todo.extend(zip(a.args, b.args))
    return env


@dataclass(frozen=True)
class Profile:
    toolchain: str
    fundamental: frozenset
    nominal: frozenset

    def root(self, t):
        if t.variable:
            raise ValueError("generic blanket-root metadata is outside this experiment")
        if t.name in self.fundamental:
            if len(t.args) != 1:
                raise ValueError("only unary fundamental constructors are modeled")
            return self.root(t.args[0])
        if t.name not in self.nominal:
            raise ValueError(f"missing constructor metadata: {t.name}")
        return t


@dataclass(frozen=True)
class Atom:
    kind: str
    target: Type

    def apply(self, env):
        return Atom(self.kind, subst(self.target, env))


def closure(facts):
    """Bundle's implication is the policy being tested, not a Rust theorem."""
    facts = set(facts)
    for fact in list(facts):
        if fact.kind == "Bundle":
            facts.add(Atom("Partial", fact.target))
            if Atom("NativeEq", fact.target) in facts:
                facts.add(Atom("EqLaw", fact.target))
    return facts


@dataclass(frozen=True)
class Finite:
    """Relation on {0,1}; bits (a*2+b) indicate related pairs."""
    mask: int

    def relates(self, a, b):
        return bool(self.mask & (1 << (2 * a + b)))

    def partial(self):
        r = self.relates
        return (all(r(a, b) == r(b, a) for a in range(2) for b in range(2))
                and all(not (r(a, b) and r(b, c)) or r(a, c)
                        for a in range(2) for b in range(2) for c in range(2)))

    def total_equivalence(self):
        return self.partial() and all(self.relates(a, a) for a in range(2))


@dataclass(frozen=True)
class Delegate:
    parameter: Type


def proves(relation, law, facts, env):
    if isinstance(relation, Finite):
        return relation.partial() if law == "Partial" else relation.total_equivalence()
    return Atom(law, subst(relation.parameter, env)) in closure(facts)


@dataclass(frozen=True)
class EqImpl:
    identity: str
    target: Type
    conditions: tuple = ()


@dataclass(frozen=True)
class Certificate:
    """An explicit proof submission, tied to the exact native implementation.

    The experiment validates its stated relation and prerequisites. It does not
    prove that the native method computes the relation: Rust probes test selected
    examples of that separate bridge obligation.
    """
    native_id: str
    relation: object
    requires: tuple = ()
    dependencies: tuple = ()


@dataclass(frozen=True)
class Candidate:
    name: str
    root: Type
    relation: object
    prerequisites: tuple = ()
    dependencies: tuple = ()


class Registry:
    def __init__(self, profile, implementations, certificates, candidates):
        self.profile = profile
        self.implementations = implementations
        self.certificates = certificates
        self.candidates = candidates
        ids = [i.identity for i in implementations]
        if len(ids) != len(set(ids)):
            raise ValueError("duplicate native implementation identity")

    def check(self, name, stack=()):
        if name in stack:
            return False, ["cyclic certificate dependency: " + " -> ".join((*stack, name))]
        if name not in self.candidates:
            return False, [f"missing dependency certificate: {name}"]
        candidate = self.candidates[name]
        errors = []
        if not proves(candidate.relation, "Partial", candidate.prerequisites, {}):
            errors.append("own symmetry/transitivity not established under recorded prerequisites")
        deps = set(candidate.dependencies)
        for native in self.implementations:
            try:
                root = self.profile.root(native.target)
            except ValueError as e:
                errors.append(str(e))
                continue
            env = unify(candidate.root, root)
            if env is None:
                continue
            facts = closure(a.apply(env) for a in (*candidate.prerequisites, *native.conditions))
            context = ", ".join(sorted(f"{a.kind}({a.target})" for a in facts)) or "true"
            label = f"{native.identity} ({native.target}), under {context}"
            cert = self.certificates.get(native.identity)
            if cert is None:
                errors.append(f"missing Eq law certificate for {label}")
                continue
            if cert.native_id != native.identity or cert.relation != candidate.relation:
                errors.append(f"certificate identity or relation mismatch for {label}")
                continue
            required = {a.apply(env) for a in cert.requires}
            if not required <= facts:
                errors.append(f"unjustified certificate prerequisites for {label}")
                continue
            if not proves(cert.relation, "EqLaw", facts, env):
                errors.append(f"reflexivity/equivalence not established for {label}")
            deps.update(cert.dependencies)
        for dependency in sorted(deps):
            ok, reasons = self.check(dependency, (*stack, name))
            if not ok:
                errors.extend(reasons)
        return not errors, errors

    def fingerprint(self):
        # Deterministic input binding only. This neither extracts metadata nor
        # authenticates its issuer; a production importer must do both.
        data = [self.profile.toolchain, sorted(self.profile.fundamental),
                sorted(self.profile.nominal), repr(self.implementations),
                repr(sorted(self.certificates.items())), repr(sorted(self.candidates.items()))]
        return hashlib.sha256(json.dumps(data).encode()).hexdigest()

    def publish(self, name):
        ok, errors = self.check(name)
        if not ok:
            raise ValueError("; ".join(errors))
        return name, self.fingerprint()

    def import_artifact(self, artifact):
        name, fingerprint = artifact
        if fingerprint != self.fingerprint():
            raise ValueError("metadata/dependency/toolchain changed: recheck certificate")
        return self.check(name)
