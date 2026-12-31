---
title: "RDF 1.2 Full"
nav_order: 3
permalink: /rdf12/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf12"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.2 Full

RDF 1.2 is the draft of the next version of RDF. It adds two things to RDF 1.1:

- **Triple terms**: a fact used as a value, so that you can say something about it. *The company register said that Harbour Property owns Quayside House Ltd.*
- **The direction of a text**: right to left for Arabic and Hebrew, for example.

A product that can't handle triple terms can claim the smaller level, [`rdf12-basic`](rdf12-basic.md). As long as RDF 1.2 is a draft, name the date of the text that you used. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Also triple terms and text with a base direction. W3C version label "1.2". |
| **Token** | `rdf12` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf12` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF data model](../terms.md#group-rdf) |
| **Registered family** | [RDF data model](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [RDF 1.2 Concepts and Abstract Data Model](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/) (version 1.2, 2026-11-16) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [RDF 1.2 Basic](../rdf/rdf12-basic.md) |
| **Is required by** | [RDF 1.2 Turtle](../rdf/rdf12-turtle.md), [RDF 1.2 TriG](../rdf/rdf12-trig.md), [RDF 1.2 N-Triples](../rdf/rdf12-n-triples.md), [RDF 1.2 N-Quads](../rdf/rdf12-n-quads.md), [RDF 1.2 RDF/XML](../rdf/rdf12-xml.md) |
| **Also close to it** | [RDF-star and SPARQL-star](../rdf/rdf-star-2021.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf12> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
