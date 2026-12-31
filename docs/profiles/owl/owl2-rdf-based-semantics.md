---
title: "OWL 2 RDF-Based Semantics"
nav_order: 7
permalink: /owl2-rdf-based-semantics/
grapharch:
  subject: "http://www.w3.org/ns/entailment/OWL-RDF-Based"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 RDF-Based Semantics

OWL 2 has two definitions of what follows from an ontology. This one starts from the RDF triples, and works for every RDF graph. All conclusions of RDFS are part of it.

The other one is [`owl2-direct-semantics`](owl2-direct-semantics.md). They agree on most things, but not on everything. So a test has to say which one it is for.

Many products use a set of rules that finds a part of these conclusions: [`owl2-rl-rdf-rules`](owl2-rl-rdf-rules.md). More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Meaning of any RDF graph with OWL terms. Includes the meaning of RDFS with datatypes. |
| **Token** | `owl2-rdf-based-semantics` |
| **Address** | `http://www.w3.org/ns/entailment/OWL-RDF-Based` (of the publisher of the specification) |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 semantics](../terms.md#group-owl-semantics) |
| **Registered family** | [OWL 2 semantics](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language RDF-Based Semantics](https://www.w3.org/TR/2012/REC-owl2-rdf-based-semantics-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [OWL 2 RL/RDF rules](../owl/owl2-rl-rdf-rules.md), [RDFS entailment (any version)](../rdfs/rdfs.md) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/all.rdf>: 351 approved cases |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
