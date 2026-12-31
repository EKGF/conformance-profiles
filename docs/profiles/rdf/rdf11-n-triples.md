---
title: "RDF 1.1 N-Triples"
nav_order: 9
permalink: /rdf11-n-triples/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11-n-triples"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1 N-Triples

The simplest format for RDF: one fact on each line, all names written in full.

```text
<http://example.org/harbour> <http://example.org/owns> <http://example.org/quayside> .
```

The files are long, but very easy for a program. You can split them, join them, and read them line by line. Every N-Triples file is also a Turtle file. For more than one graph there is [`rdf11-n-quads`](rdf11-n-quads.md). More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | N-Triples without triple terms. |
| **Token** | `rdf11-n-triples` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11-n-triples` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 N-Triples](https://www.w3.org/TR/2014/REC-n-triples-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.1 Turtle](../rdf/rdf11-turtle.md), [RDF 1.2 N-Triples](../rdf/rdf12-n-triples.md) |
| **Requires** | [RDF 1.1](../rdf/rdf11.md) |
| **Format** | <http://www.w3.org/ns/formats/N-Triples> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-n-triples>: 70 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
