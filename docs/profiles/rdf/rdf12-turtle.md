---
title: "RDF 1.2 Turtle"
nav_order: 6
permalink: /rdf12-turtle/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf12-turtle"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.2 Turtle

The **draft** of the next version of Turtle. It adds a way to write facts about facts, and the direction of a text:

```turtle
ex:harbour ex:owns ex:quayside {| ex:since 2021 |} .
```

Every file of [`rdf11-turtle`](rdf11-turtle.md) stays valid. A program for 1.1 can't read the new parts. Name the date of the draft in a claim. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Turtle with triple terms and base direction. |
| **Token** | `rdf12-turtle` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf12-turtle` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [RDF 1.2 Turtle](https://www.w3.org/TR/2026/WD-rdf12-turtle-20261218/) (version 1.2, 2026-12-18) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [RDF 1.1 Turtle](../rdf/rdf11-turtle.md), [RDF 1.2 N-Triples](../rdf/rdf12-n-triples.md) |
| **Requires** | [RDF 1.2 Full](../rdf/rdf12.md) |
| **Format** | <http://www.w3.org/ns/formats/Turtle> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf12/rdf-turtle>: 109 cases on 28 December 2026, next to those for 1.1; folders syntax and eval |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
