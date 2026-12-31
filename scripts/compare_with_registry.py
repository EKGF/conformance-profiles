#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["rdflib==7.6.0"]
# ///
"""Check that the families in profiles.ttl are those of the registry of the EKGF.

The registry is dataset/well-known-families.ttl on the main branch of EKGF/ekg-ontologies. The argument
can be another file or address, such as that file in a branch.
"""
import sys

import rdflib
from rdflib.namespace import RDF, RDFS

from profile_data import ARTGOV, Data

ADDRESS = 'https://raw.githubusercontent.com/EKGF/ekg-ontologies/main/dataset/well-known-families.ttl'
W3C = rdflib.URIRef('urn:uuid:3129ef76-7e6d-48d4-92c2-4fe98c9621ce')

registry = rdflib.Graph().parse(sys.argv[1] if len(sys.argv) > 1 else ADDRESS, format='turtle')
artgov = rdflib.Namespace(ARTGOV)
theirs = {str(f): str(registry.value(f, RDFS.label)) for f in registry.subjects(RDF.type, artgov.Family)}
ours = Data.load().registered
problems = [f'{name}: the registry has no {iri}' for iri, name in ours.items() if iri not in theirs]
problems += [f'{name}: the registry calls it {theirs[iri]!r}' for iri, name in ours.items()
             if theirs.get(iri, name) != name]
problems += [f'{theirs[str(f)]}: a family of the W3C that profiles.ttl does not have'
             for f in registry.subjects(artgov.governedBy, W3C) if str(f) in theirs and str(f) not in ours]
if not theirs:
    problems.append('the registry has no families')
if problems:
    print('\n'.join(sorted(problems)), file=sys.stderr)
    sys.exit(1)
print(f'the same {len(ours)} families')
