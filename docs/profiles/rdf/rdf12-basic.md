---
title: "RDF 1.2 Basic"
nav_order: 2
permalink: /rdf12-basic/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf12-basic"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.2 Basic

RDF 1.2 is a draft with two levels. This is the smaller one. It leaves out **triple terms**, the new way to say something about a fact, such as *the company register said that Harbour Property owns Quayside House Ltd*.

It is meant for products that are not ready for triple terms. They can still exchange data with products for 1.2.

The other level is [`rdf12`](rdf12.md). All RDF 1.1 data ([`rdf11`](rdf11.md)) is valid here. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | RDF 1.2 without triple terms. W3C version label "1.2-basic". |
| **Token** | `rdf12-basic` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf12-basic` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF data model](../terms.md#group-rdf) |
| **Registered family** | [RDF data model](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [RDF 1.2 Concepts and Abstract Data Model](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/) (version 1.2, 2026-11-16) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.2 Full](../rdf/rdf12.md) |
| **Has the profiles** | [RDF 1.1](../rdf/rdf11.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf12>: no separate list of basic tests |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
