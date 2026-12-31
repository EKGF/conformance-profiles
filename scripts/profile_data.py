"""The content of profiles.ttl as checked, typed values. Every rule about the data is here."""
from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

from turtle_subset import RDF, XSD, Blank, Iri, Literal, Reader

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'profiles.ttl'

PROF = 'http://www.w3.org/ns/dx/prof/'
ROLE = PROF + 'role/'
DCT = 'http://purl.org/dc/terms/'
RDFS = 'http://www.w3.org/2000/01/rdf-schema#'
SKOS = 'http://www.w3.org/2004/02/skos/core#'
OWL = 'http://www.w3.org/2002/07/owl#'
FOAF = 'http://xmlns.com/foaf/0.1/'
ARTGOV = 'https://ekgf.org/ontology/artifact-governance#'
REGISTRY = 'https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl'

TOKEN = re.compile(r'[a-z][a-z0-9]*(?:[.-][a-z0-9]+)*')
VERSION = re.compile(r'[0-9]+(?:\.[0-9]+)*')
# Folders and pages of the website that are not profiles.
RESERVED = {'choose', 'code', 'data', 'documentation', 'families', 'guide', 'iri', 'list', 'pdf',
            'profiles', 'repository', 'spec', 'spec-versions', 'start', 'terms', 'texts', 'uc'}


class DataError(Exception):
    """profiles.ttl breaks a rule."""


@dataclass(frozen=True)
class Term:
    """One value of a list of our own: a group, a status, a product and so on."""
    iri: str
    local: str
    token: str
    label: str
    definition: str
    homepage: str = ''
    kind: str = ''


@dataclass(frozen=True)
class Document:
    """The text that a profile names as its specification."""
    address: str
    title: str
    version: str
    date: str
    publisher: str
    access: str


@dataclass(frozen=True)
class Artifact:
    address: str
    note: str


@dataclass
class Profile:
    token: str
    iri: str
    label: str
    description: str
    group: str
    status: str
    stability: str
    is_profile_of: list[str]
    requires: list[str]
    parts: list[str]
    replaces: list[str]
    close_to: list[str]
    options: list[str]
    formats: list[str]
    document: str = ''
    specification: str = ''
    tests: list[Artifact] = field(default_factory=list)
    product: str = ''
    product_version: str = ''
    variant: str = ''
    registered: str = ''

    @property
    def is_draft(self) -> bool:
        return self.stability.endswith('#draft')


class Data:
    """All of profiles.ttl. Creating it checks it."""

    def __init__(self, text: str):
        reader = Reader(text)
        self.base = reader.base
        self.conf = reader.prefixes['conf']
        self._facts: dict = {}
        for subject, predicate, value in reader.triples:
            self._facts.setdefault(subject, {}).setdefault(predicate.value, []).append(value)
        if not re.fullmatch(r'https://[^?#]+/', self.base):
            raise DataError(f'the base {self.base} is not an https address that ends in a slash')
        if not self.conf.startswith(self.base):
            raise DataError('the terms are not under the base')
        self.title = self._text(Iri(self.base), DCT + 'title')
        self.description = self._text(Iri(self.base), DCT + 'description')
        # The families of the EKGF registry. The families below are the chapters of the guide.
        self.registered = {s.value: self._text(s, RDFS + 'label') for s, f in self._facts.items()
                           if Iri(ARTGOV + 'Family') in f.get(RDF + 'type', ())}
        self.families = self._terms('families', 'family-')
        self.groups = self._terms('groups', 'group-')
        self.statuses = self._terms('statuses')
        self.accesses = self._terms('accesses')
        self.publisher_kinds = self._terms('publisher-kinds')
        self.publishers = self._typed(FOAF + 'Agent', 'publisher-')
        self.stabilities = self._terms('stabilities')
        self.option_sets = self._typed(self.conf + 'OptionSet', 'options-')
        self.products = self._typed(self.conf + 'Product', 'product-')
        self.documents = {s.value: self._document(s) for s, f in self._facts.items()
                          if DCT + 'title' in f and s.value != self.base}
        self.profiles = [self._profile(s) for s, f in self._facts.items()
                         if Iri(PROF + 'Profile') in f.get(RDF + 'type', ())]
        self._known_subjects()
        self._check_profiles()
        self._check_registered()

    @classmethod
    def load(cls, path: Path = SOURCE) -> 'Data':
        return cls(path.read_text(encoding='utf-8'))

    def is_ours(self, iri: str) -> bool:
        return iri.startswith(self.base)

    @property
    def data_file(self) -> str:
        """Where the website has this file."""
        return self.base + 'list/profiles.ttl'

    def own_terms(self) -> list[str]:
        """The local names of all terms of our own, in the order of the file."""
        return [s.value[len(self.conf):] for s in self._facts
                if isinstance(s, Iri) and s.value.startswith(self.conf)]

    def term_label(self, local: str) -> str:
        return self._label(Iri(self.conf + local))

    def term_definition(self, local: str) -> str:
        return self._text(Iri(self.conf + local), SKOS + 'definition')

    def term_types(self, local: str) -> list[str]:
        return [t.value for t in self._facts[Iri(self.conf + local)][RDF + 'type']]

    def by_iri(self) -> dict[str, Profile]:
        return {p.iri: p for p in self.profiles}

    def family(self, group: str) -> Term:
        """The family that a group is in."""
        return self.families[self.groups[group].kind]

    def family_of(self, profile: Profile) -> Term:
        return self.family(profile.group)

    def of_family(self, family: Term) -> list[Profile]:
        return [p for p in self.profiles if self.family_of(p) == family]

    # Reading

    def _one(self, subject, predicate, optional=False):
        values = self._facts[subject].get(predicate, [])
        if len(values) == 1:
            return values[0]
        if not values and optional:
            return None
        raise DataError(f'{subject} has {len(values)} values for {predicate}')

    def _text(self, subject, predicate, optional=False) -> str:
        value = self._one(subject, predicate, optional)
        if value is None:
            return ''
        if not isinstance(value, Literal) or not value.value.strip():
            raise DataError(f'{predicate} of {subject} is not a text')
        return value.value

    def _link(self, subject, predicate, optional=False) -> str:
        value = self._one(subject, predicate, optional)
        if value is None:
            return ''
        if not isinstance(value, Iri):
            raise DataError(f'{predicate} of {subject} is not an IRI')
        return value.value

    def _links(self, subject, predicate) -> list[str]:
        values = self._facts[subject].get(predicate, [])
        if not all(isinstance(v, Iri) for v in values):
            raise DataError(f'{predicate} of {subject} has a value that is not an IRI')
        return [v.value for v in values]

    def _label(self, subject) -> str:
        return (self._text(subject, SKOS + 'prefLabel', True)
                or self._text(subject, RDFS + 'label'))

    def _term(self, subject: Iri, prefix: str) -> Term:
        local = subject.value.removeprefix(self.conf)
        if local == subject.value or not local.startswith(prefix):
            raise DataError(f'{subject.value} does not start with conf:{prefix}')
        return Term(subject.value, local, local[len(prefix):], self._label(subject),
                    self._text(subject, SKOS + 'definition'),
                    self._link(subject, FOAF + 'homepage', True),
                    self._link(subject, self.conf + 'publisherKind', True)
                    or self._link(subject, DCT + 'publisher', True)
                    or self._link(subject, SKOS + 'broader', True))

    def _terms(self, scheme: str, prefix: str = '') -> dict[str, Term]:
        wanted = Iri(self.conf + scheme)
        return {s.value: self._term(s, prefix) for s, f in self._facts.items()
                if wanted in f.get(SKOS + 'inScheme', ())}

    def _typed(self, kind: str, prefix: str) -> dict[str, Term]:
        return {s.value: self._term(s, prefix) for s, f in self._facts.items()
                if Iri(kind) in f.get(RDF + 'type', ())}

    def _document(self, subject: Iri) -> Document:
        date = self._one(subject, DCT + 'issued', True)
        forms = {'date': r'\d{4}-\d\d-\d\d', 'gYearMonth': r'\d{4}-\d\d', 'gYear': r'\d{4}'}
        if date and not any(date.datatype == XSD + name and re.fullmatch(form, date.value)
                            for name, form in forms.items()):
            raise DataError(f'{subject.value} has the date {date}')
        document = Document(subject.value, self._text(subject, DCT + 'title'),
                            self._text(subject, OWL + 'versionInfo', True),
                            date.value if date else '',
                            self._link(subject, DCT + 'publisher'),
                            self._link(subject, self.conf + 'access'))
        self._member(document.publisher, self.publishers, subject.value)
        self._member(document.access, self.accesses, subject.value)
        self._check_w3c_address(document)
        return document

    def _profile(self, subject: Iri) -> Profile:
        allowed = {RDF + 'type', PROF + 'hasToken', RDFS + 'label', DCT + 'description',
                   PROF + 'isProfileOf', PROF + 'hasResource', DCT + 'requires', DCT + 'hasPart',
                   DCT + 'replaces', DCT + 'format', ARTGOV + 'inFamily'} | {self.conf + n for n in (
                       'group', 'status', 'stability', 'options', 'closeTo', 'product', 'productVersion',
                       'variant')}
        for predicate in self._facts[subject]:
            if predicate not in allowed:
                raise DataError(f'{subject.value} has the unexpected property {predicate}')
        token = self._one(subject, PROF + 'hasToken')
        if not isinstance(token, Literal) or token.datatype != XSD + 'token':
            raise DataError(f'{subject.value} has a token that is not an xsd:token')
        profile = Profile(
            token.value, subject.value, self._text(subject, RDFS + 'label'),
            self._text(subject, DCT + 'description'),
            self._link(subject, self.conf + 'group'), self._link(subject, self.conf + 'status'),
            self._link(subject, self.conf + 'stability'),
            self._links(subject, PROF + 'isProfileOf'), self._links(subject, DCT + 'requires'),
            self._links(subject, DCT + 'hasPart'), self._links(subject, DCT + 'replaces'),
            self._links(subject, self.conf + 'closeTo'),
            self._links(subject, self.conf + 'options'),
            self._links(subject, DCT + 'format'),
            product=self._link(subject, self.conf + 'product', True),
            product_version=self._text(subject, self.conf + 'productVersion', True),
            variant=self._text(subject, self.conf + 'variant', True),
            registered=self._link(subject, ARTGOV + 'inFamily', True))
        for node in self._facts[subject].get(PROF + 'hasResource', []):
            self._resource(profile, node)
        return profile

    def _resource(self, profile: Profile, node):
        if not isinstance(node, Blank):
            raise DataError(f'{profile.token}: write each resource between [ and ]')
        role = self._link(node, PROF + 'hasRole')
        address = self._link(node, PROF + 'hasArtifact')
        note = self._text(node, RDFS + 'comment', True)
        if role == ROLE + 'validation':
            profile.tests.append(Artifact(address, note))
        elif note:
            raise DataError(f'{profile.token}: put the note {note!r} in the description')
        elif role == ROLE + 'specification' and not profile.document:
            profile.document, profile.specification = address.split('#')[0], address
            self._member(profile.document, self.documents, profile.token)
        else:
            raise DataError(f'{profile.token}: unexpected or second resource with role {role}')

    # Checking

    @staticmethod
    def _member(value: str, known, where: str):
        if value not in known:
            raise DataError(f'{where}: {value} is not described in the file')

    @staticmethod
    def _check_w3c_address(document: Document):
        """The address of a dated W3C text has its date."""
        match = re.search(r'/TR/(\d{4})/[A-Z]+-.*-(\d{4})(\d\d)(\d\d)/$', document.address)
        if '/TR/' in document.address and (
                not match or match[1] != match[2]
                or document.date != f'{match[2]}-{match[3]}-{match[4]}'):
            raise DataError(f'{document.address} does not agree with the date {document.date}')

    def _known_subjects(self):
        known = {self.base} | set(self.documents) | set(self.registered) | {p.iri for p in self.profiles}
        for subject in self._facts:
            if isinstance(subject, Iri) and subject.value not in known \
                    and not subject.value.startswith(self.conf):
                raise DataError(f'{subject.value} is not a profile, a term or a specification')
        for local in self.own_terms():
            self.term_label(local), self.term_definition(local)
        used = {p.document for p in self.profiles}
        for address in self.documents:
            self._member(address, used, 'a specification that no profile uses')
        for publisher in self.publishers.values():
            self._member(publisher.kind, self.publisher_kinds, publisher.iri)
        for options in self.option_sets.values():
            self._member(options.kind, self.publishers, options.iri)

    def _check_profiles(self):
        positions = [self._one(Iri(g), self.conf + 'position').value for g in self.groups]
        if positions != [str(i) for i in range(1, len(positions) + 1)]:
            raise DataError(f'the groups have the positions {positions}')
        for group in self.groups.values():
            self._member(group.kind, self.families, group.iri)
        for family in self.families:
            self._member(family, {g.kind for g in self.groups.values()}, 'a family without a group')
        profiles, tokens = self.by_iri(), set()
        for p in self.profiles:
            if not TOKEN.fullmatch(p.token) or p.token in RESERVED:
                raise DataError(f'{p.token!r} cannot be a token')
            if p.token in tokens:
                raise DataError(f'the token {p.token} is there twice')
            tokens.add(p.token)
            if self.is_ours(p.iri) and p.iri != self.base + p.token:
                raise DataError(f'{p.iri} does not end in its token {p.token}')
            self._member(p.group, self.groups, p.token)
            self._member(p.status, self.statuses, p.token)
            self._member(p.stability, self.stabilities, p.token)
            for options in p.options:
                self._member(options, self.option_sets, p.token)
            for related in p.is_profile_of + p.requires + p.parts + p.replaces + p.close_to:
                self._member(related, profiles, p.token)
                if related == p.iri:
                    raise DataError(f'{p.token} has a relation with itself')
            for related in p.close_to:
                if p.iri in profiles[related].close_to:
                    raise DataError(f'{p.token} and {related}: say at one side only that they are close')
            self._check_status(p)
            self._check_compatibility(p, profiles)
        names = {re.sub('[.-]', '_', token) for token in tokens}
        if len(names) != len(tokens):
            raise DataError('two tokens differ only in "." and "-"')
        for relation in ('is_profile_of', 'requires', 'parts', 'replaces'):
            self._check_circles(relation, profiles)
        for p in self.profiles:
            self._check_without_drafts(p, profiles)

    def _check_registered(self):
        """A family of the registry is one group with the same name, and has every profile of the W3C."""
        groups: dict[str, str] = {}
        for p in self.profiles:
            publisher = self.documents[p.document].publisher if p.document else ''
            of_w3c = publisher == self.conf + 'publisher-w3c' or p.iri.startswith('http://www.w3.org/')
            if not p.registered:
                if of_w3c:
                    raise DataError(f'{p.token} is of the W3C and has no artgov:inFamily')
                continue
            self._member(p.registered, self.registered, p.token)
            if groups.setdefault(p.registered, p.group) != p.group:
                raise DataError(f'{p.token}: its family has profiles in two groups')
        for family, name in self.registered.items():
            self._member(family, groups, 'a family without a profile')
            if self.groups[groups[family]].label != name:
                raise DataError(f'the group of the family {name!r} has another name')
        if len(set(groups.values())) != len(groups):
            raise DataError('a group has profiles of two families')

    @staticmethod
    def _check_without_drafts(p: Profile, profiles):
        """A release has no drafts, so what goes through a draft is lost there."""
        def above(iri: str, with_drafts: bool) -> set[str]:
            found = set()
            for base in profiles[iri].is_profile_of:
                if with_drafts or not profiles[base].is_draft:
                    found |= {base} | above(base, with_drafts)
            return found

        lost = {iri for iri in above(p.iri, True) - above(p.iri, False)
                if not profiles[iri].is_draft}
        if lost and not p.is_draft:
            raise DataError(f'{p.token} is a profile of {sorted(lost)} only through a draft')

    def _check_status(self, p: Profile):
        """The address of a W3C text says which kind of text it is."""
        match = re.search(r'/TR/\d{4}/([A-Z]+)-', p.document)
        kinds = {'REC': 'recommendation', 'CR': 'candidate-recommendation', 'NOTE': 'note',
                 'CRD': 'candidate-recommendation-draft', 'WD': 'working-draft'}
        status = p.status.removeprefix(self.conf)
        if match and status not in (kinds.get(match[1]), 'no-standard'):
            raise DataError(f'{p.token}: status {status}, but the address says {match[1]}')

    def _check_compatibility(self, p: Profile, profiles):
        if not p.product:
            if p.product_version or p.variant or p.token.startswith('compat-') \
                    or p.status == self.conf + 'product-behaviour':
                raise DataError(f'{p.token} looks like a compatibility profile without a product')
            return
        self._member(p.product, self.products, p.token)
        if not VERSION.fullmatch(p.product_version):
            raise DataError(f'{p.token}: {p.product_version!r} is not a version')
        parts = ['compat', self.products[p.product].token, p.product_version, p.variant]
        if p.token != '-'.join(filter(None, parts)):
            raise DataError(f'{p.token} is not compat-<product>-<version>[-<variant>]')
        if p.status != self.conf + 'product-behaviour':
            raise DataError(f'{p.token} has the wrong status')
        for base in p.is_profile_of:
            if not profiles[base].product:
                raise DataError(f'{p.token} cannot be a profile of the standard {base}')

    @staticmethod
    def _check_circles(relation: str, profiles: dict[str, Profile]):
        done: set[str] = set()

        def visit(iri: str, path: tuple[str, ...]):
            if iri in path:
                raise DataError(f'{relation} goes in a circle at {iri}')
            if iri not in done:
                for following in getattr(profiles[iri], relation):
                    visit(following, path + (iri,))
                done.add(iri)

        for iri in profiles:
            visit(iri, ())
