---
title: "RDF 1.1 Turtle"
nav_order: 5
permalink: /rdf11-turtle/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11-turtle"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1 Turtle

Turtle is the format for RDF that people read and write most easily:

```turtle
@prefix ex: <http://example.org/> .
ex:harbour ex:owns ex:quayside ; ex:name "Harbour Property" .
```

It holds one graph. For several graphs in one file there is [`rdf11-trig`](rdf11-trig.md). For large files, where speed matters more than reading, there is [`rdf11-n-triples`](rdf11-n-triples.md).

Reading and writing are two abilities. Say in a claim which ones a product has. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Turtle without triple terms. |
| **Token** | `rdf11-turtle` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11-turtle` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Turtle](https://www.w3.org/TR/2014/REC-turtle-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.2 Turtle](../rdf/rdf12-turtle.md) |
| **Has the profiles** | [RDF 1.1 N-Triples](../rdf/rdf11-n-triples.md) |
| **Requires** | [RDF 1.1](../rdf/rdf11.md) |
| **Format** | <http://www.w3.org/ns/formats/Turtle> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-turtle>: 313 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
