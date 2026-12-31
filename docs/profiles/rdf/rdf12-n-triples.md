---
title: "RDF 1.2 N-Triples"
nav_order: 10
permalink: /rdf12-n-triples/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf12-n-triples"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.2 N-Triples

The next version of N-Triples, the format with one fact on each line. It adds facts about facts and the direction of a text.

It also describes a **canonical** form: exactly one way to write each fact. That helps when you compare files or sign them.

On 28 December 2026 it is a Candidate Recommendation, a **draft** that W3C asks people to try out. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | N-Triples with triple terms and base direction; also the canonical form. |
| **Token** | `rdf12-n-triples` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf12-n-triples` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Candidate Recommendation](../terms.md#candidate-recommendation) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [RDF 1.2 N-Triples](https://www.w3.org/TR/2026/CR-rdf12-n-triples-20261222/) (version 1.2, 2026-12-22) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.2 Turtle](../rdf/rdf12-turtle.md) |
| **Has the profiles** | [RDF 1.1 N-Triples](../rdf/rdf11-n-triples.md) |
| **Requires** | [RDF 1.2 Full](../rdf/rdf12.md) |
| **Format** | <http://www.w3.org/ns/formats/N-Triples> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf12/rdf-n-triples>: 75 cases on 28 December 2026, next to those for 1.1; folders syntax and c14n |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
