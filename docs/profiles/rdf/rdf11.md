---
title: "RDF 1.1"
nav_order: 1
permalink: /rdf11/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1

RDF writes down facts in three parts: subject, predicate, object. For example, *Harbour Property – owns – Quayside House Ltd*. This profile is about the facts themselves, in the version that is the standard today.

A product normally doesn't claim this profile alone. It claims a format, such as [`rdf11-turtle`](rdf11-turtle.md), or a language, such as [`sparql11-query`](../sparql/sparql11-query.md), and that brings RDF 1.1 with it.

All RDF 1.1 data is also valid in the draft of version 1.2. The page [RDF and its formats](../../families/rdf.md) explains RDF from the start.

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Graphs and datasets without triple terms. W3C version label "1.1". |
| **Token** | `rdf11` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF data model](../terms.md#group-rdf) |
| **Registered family** | [RDF data model](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Concepts and Abstract Syntax](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.2 Basic](../rdf/rdf12-basic.md) |
| **Is required by** | [RDF 1.1 Turtle](../rdf/rdf11-turtle.md), [RDF 1.1 TriG](../rdf/rdf11-trig.md), [RDF 1.1 N-Triples](../rdf/rdf11-n-triples.md), [RDF 1.1 N-Quads](../rdf/rdf11-n-quads.md), [RDF 1.1 RDF/XML](../rdf/rdf11-xml.md), [JSON-LD 1.1](../rdf/json-ld11.md) |
| **Also close to it** | [rdflib 7.6.0](../products/compat-rdflib-7.6.0.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11>: through the syntaxes; the model has no tests of its own |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
