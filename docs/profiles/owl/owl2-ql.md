---
title: "OWL 2 QL"
nav_order: 4
permalink: /owl2-ql/
grapharch:
  subject: "http://www.w3.org/ns/owl-profile/QL"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 QL

This size of OWL 2 is made for a small set of definitions on top of a great many facts. The facts can stay in an SQL database. A program rewrites your question, so that the database gives the answers that follow from the definitions too.

The price: no chains of relations, and no statement that two names mean the same thing.

QL stands for "query language", because questions become questions to a database. More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | A part of OWL 2 DL for queries over large amounts of data. A query can be rewritten to SQL. |
| **Token** | `owl2-ql` |
| **Address** | `http://www.w3.org/ns/owl-profile/QL` (of the publisher of the specification) |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 language](../terms.md#group-owl-language) |
| **Registered family** | [OWL 2 language](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [OWL 2 DL](../owl/owl2-dl.md) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/profile-QL.rdf>: 45 approved cases |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
