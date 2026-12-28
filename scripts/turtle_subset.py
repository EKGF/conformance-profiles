"""Read the part of Turtle that profiles.ttl uses, and refuse everything else.

It has no dependencies, so that anyone with Python can run the generator. The test
`test_turtle_subset.py` compares its result with that of rdflib when rdflib is there.
"""
from __future__ import annotations

import re
from dataclasses import dataclass
from urllib.parse import urljoin

RDF = 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'
XSD = 'http://www.w3.org/2001/XMLSchema#'


def resolve(base: str, reference: str) -> str:
    """The address that a reference stands for. Before Python 3.14, urljoin loses a '#' at the end."""
    address = urljoin(base, reference)
    return address + '#' if reference.endswith('#') and not address.endswith('#') else address


class TurtleError(Exception):
    """The text is not in the supported part of Turtle."""


@dataclass(frozen=True, order=True)
class Iri:
    value: str


@dataclass(frozen=True, order=True)
class Blank:
    number: int


@dataclass(frozen=True, order=True)
class Literal:
    value: str
    datatype: str = XSD + 'string'
    language: str = ''


TOKENS = re.compile(r'''
    (?P<space>\s+|\#[^\n]*)
  | (?P<iri><[^<>"{}|^`\\\x00-\x20]*>)
  | (?P<string>"(?:[^"\\\n]|\\["\\])*")
  | (?P<directive>@(?:prefix|base)\b)
  | (?P<language>@[a-z]+(?:-[a-z0-9]+)*)
  | (?P<datatype>\^\^)
  | (?P<name>(?:[a-z][a-z0-9]*)?:(?:[A-Za-z0-9_](?:[A-Za-z0-9_.-]*[A-Za-z0-9_-])?)?)
  | (?P<integer>[0-9]+(?![A-Za-z0-9_.:]*[A-Za-z:]))
  | (?P<a>a(?![A-Za-z0-9_:-]))
  | (?P<mark>[.;,\[\]])
''', re.VERBOSE)


class Reader:
    """Reads one document. `triples` keeps the order of the text."""

    def __init__(self, text: str):
        self.base = ''
        self.prefixes: dict[str, str] = {}
        self.triples: list[tuple] = []
        self._seen: set[tuple] = set()
        self._blanks = 0
        self._tokens = self._split(text)
        self._at = 0
        while self._peek()[0] != 'end':
            self._statement()

    @staticmethod
    def _split(text: str) -> list[tuple[str, str, int]]:
        tokens, at, line = [], 0, 1
        while at < len(text):
            match = TOKENS.match(text, at)
            if not match:
                raise TurtleError(f'line {line}: cannot read {text[at:at + 20]!r}')
            if match.lastgroup != 'space':
                tokens.append((match.lastgroup, match[0], line))
            line += match[0].count('\n')
            at = match.end()
        return tokens + [('end', '', line)]

    def _peek(self):
        return self._tokens[self._at]

    def _next(self, *wanted: str):
        token = self._tokens[self._at]
        if token[0] not in wanted and token[1] not in wanted:
            raise TurtleError(f'line {token[2]}: found {token[1] or "the end"!r}, '
                              f'expected {" or ".join(wanted)}')
        self._at += 1
        return token

    def _iri(self) -> Iri:
        kind, text, line = self._next('iri', 'name')
        if kind == 'iri':
            value = resolve(self.base, text[1:-1])
        else:
            prefix, local = text.split(':', 1)
            if prefix not in self.prefixes:
                raise TurtleError(f'line {line}: unknown prefix {prefix!r}')
            value = self.prefixes[prefix] + local
        if ':' not in value:
            raise TurtleError(f'line {line}: {text} has no base')
        return Iri(value)

    def _statement(self):
        kind, text, _ = self._peek()
        if kind == 'directive':
            self._at += 1
            if text == '@prefix':
                name = self._next('name')
                if not name[1].endswith(':'):
                    raise TurtleError(f'line {name[2]}: {name[1]!r} is not a prefix')
                self.prefixes[name[1][:-1]] = self._iri().value
            else:
                self.base = self._iri().value
        else:
            self._pairs(self._iri(), '.')
        self._next('.')

    def _pairs(self, subject, end: str):
        while True:
            if self._peek()[0] == 'a':
                self._at += 1
                predicate = Iri(RDF + 'type')
            else:
                predicate = self._iri()
            while True:
                line = self._peek()[2]
                triple = (subject, predicate, self._object())
                if triple in self._seen:
                    raise TurtleError(f'line {line}: the same statement twice')
                self._seen.add(triple)
                self.triples.append(triple)
                if self._peek()[1] != ',':
                    break
                self._at += 1
            if self._peek()[1] != ';':
                break
            self._at += 1
        if self._peek()[1] != end:
            self._next(end)

    def _object(self):
        kind, text, _ = self._peek()
        if text == '[':
            self._at += 1
            blank = Blank(self._blanks)
            self._blanks += 1
            self._pairs(blank, ']')
            self._next(']')
            return blank
        if kind == 'integer':
            self._at += 1
            return Literal(text, XSD + 'integer')
        if kind != 'string':
            return self._iri()
        self._at += 1
        value = re.sub(r'\\(.)', r'\1', text[1:-1])
        if self._peek()[0] == 'language':
            return Literal(value, RDF + 'langString', self._next('language')[1][1:])
        if self._peek()[0] == 'datatype':
            self._at += 1
            return Literal(value, self._iri().value)
        return Literal(value)
