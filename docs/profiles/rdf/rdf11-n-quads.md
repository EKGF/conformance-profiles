---
title: "RDF 1.1 N-Quads"
nav_order: 11
permalink: /rdf11-n-quads/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11-n-quads"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1 N-Quads

N-Quads is [`rdf11-n-triples`](rdf11-n-triples.md) with a fourth part on the line: the name of the graph that the fact belongs to. So one file can hold a whole dataset.

It's a good choice for a copy of a complete database. For people, [`rdf11-trig`](rdf11-trig.md) is easier to read. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | N-Quads without triple terms. |
| **Token** | `rdf11-n-quads` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11-n-quads` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 N-Quads](https://www.w3.org/TR/2014/REC-n-quads-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.2 N-Quads](../rdf/rdf12-n-quads.md) |
| **Requires** | [RDF 1.1](../rdf/rdf11.md) |
| **Format** | <http://www.w3.org/ns/formats/N-Quads> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-n-quads>: 87 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
