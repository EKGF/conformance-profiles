#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["rdflib==7.6.0"]
# ///
"""Check that our small Turtle reader and rdflib read the same statements from profiles.ttl."""
import sys

import rdflib
from rdflib.compare import isomorphic

from profile_data import SOURCE
from turtle_subset import XSD, Blank, Iri, Literal, Reader


def node(value):
    if isinstance(value, Iri):
        return rdflib.URIRef(value.value)
    if isinstance(value, Blank):
        return rdflib.BNode(f'b{value.number}')
    assert isinstance(value, Literal)
    if value.language:
        return rdflib.Literal(value.value, lang=value.language)
    kind = None if value.datatype == XSD + 'string' else rdflib.URIRef(value.datatype)
    return rdflib.Literal(value.value, datatype=kind)


text = SOURCE.read_text(encoding='utf-8')
ours = rdflib.Graph()
for triple in Reader(text).triples:
    ours.add(tuple(map(node, triple)))
theirs = rdflib.Graph().parse(data=text, format='turtle')
if not isomorphic(ours, theirs):
    print(f'different: {len(ours)} and {len(theirs)} statements', file=sys.stderr)
    sys.exit(1)
print(f'the same {len(ours)} statements')
