---
title: "OWL 2 DL"
nav_order: 2
permalink: /owl2-dl/
grapharch:
  subject: "http://www.w3.org/ns/owl-profile/DL"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 DL

OWL 2 DL is the largest size of OWL 2 for which a reasoner can always reach an answer, at least in theory. To make that possible, an ontology has to follow some limits. For example, some combinations of a relation chain and counting are not allowed.

"Can always reach an answer" doesn't mean "soon". For large ontologies look at the smaller sizes: [`owl2-el`](owl2-el.md), [`owl2-ql`](owl2-ql.md) and [`owl2-rl`](owl2-rl.md).

DL says which ontologies are allowed. For what follows from them, add [`owl2-direct-semantics`](owl2-direct-semantics.md). More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Ontologies that follow the restrictions of section 3 of the structural specification. |
| **Token** | `owl2-dl` |
| **Address** | `http://www.w3.org/ns/owl-profile/DL` (of the publisher of the specification) |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 language](../terms.md#group-owl-language) |
| **Registered family** | [OWL 2 language](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Structural Specification and Functional-Style Syntax](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [OWL 2 Full](../owl/owl2-full.md) |
| **Has the profiles** | [OWL 2 EL](../owl/owl2-el.md), [OWL 2 QL](../owl/owl2-ql.md), [OWL 2 RL](../owl/owl2-rl.md) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/all.rdf>: 266 approved cases with species DL |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
