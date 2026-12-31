---
title: "OWL 2 Direct Semantics"
nav_order: 6
permalink: /owl2-direct-semantics/
grapharch:
  subject: "http://www.w3.org/ns/entailment/OWL-Direct"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 Direct Semantics

OWL 2 has two definitions of what follows from an ontology. This one treats the ontology as a set of statements about classes, relations and things. It goes with [`owl2-dl`](owl2-dl.md) and the smaller sizes, and most classic reasoners use it.

It is only half of a claim. The other half is the size: *[`owl2-el`](owl2-el.md) with `owl2-direct-semantics`*. The other definition is [`owl2-rdf-based-semantics`](owl2-rdf-based-semantics.md). More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Meaning of OWL 2 DL ontologies. Combine it with a language profile. |
| **Token** | `owl2-direct-semantics` |
| **Address** | `http://www.w3.org/ns/entailment/OWL-Direct` (of the publisher of the specification) |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 semantics](../terms.md#group-owl-semantics) |
| **Registered family** | [OWL 2 semantics](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Direct Semantics](https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/semantics-direct.rdf>: all 355 approved cases |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
