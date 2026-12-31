---
title: "RDF 1.2 N-Quads"
nav_order: 12
permalink: /rdf12-n-quads/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf12-n-quads"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.2 N-Quads

The **draft** of the next version of N-Quads: one fact on each line, with the name of its graph. It adds facts about facts and the direction of a text. Like [`rdf12-n-triples`](rdf12-n-triples.md) it describes a canonical form, exactly one way to write each fact. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | N-Quads with triple terms and base direction; also the canonical form. |
| **Token** | `rdf12-n-quads` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf12-n-quads` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [RDF 1.2 N-Quads](https://www.w3.org/TR/2026/WD-rdf12-n-quads-20261218/) (version 1.2, 2026-12-18) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [RDF 1.1 N-Quads](../rdf/rdf11-n-quads.md) |
| **Requires** | [RDF 1.2 Full](../rdf/rdf12.md) |
| **Format** | <http://www.w3.org/ns/formats/N-Quads> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf12/rdf-n-quads>: 72 cases on 28 December 2026, next to those for 1.1; folders syntax and c14n |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
