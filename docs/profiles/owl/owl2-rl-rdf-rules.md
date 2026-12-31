---
title: "OWL 2 RL/RDF rules"
nav_order: 8
permalink: /owl2-rl-rdf-rules/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/owl2-rl-rdf-rules"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 RL/RDF rules

The specification of OWL 2 RL has a list of ready-made rules on RDF triples. This is what a product mostly has if it "supports OWL RL".

An example of such a rule: if *x is the same as y*, and *x owns z*, then *y owns z*.

The rules work on any RDF graph. What they find is right under [`owl2-rdf-based-semantics`](owl2-rdf-based-semantics.md). For ontologies of size [`owl2-rl`](owl2-rl.md) they find all facts of certain simple forms. For other data they can miss conclusions.

They don't give everything of RDFS. For that, see [`owl2-rl-rdf-rules-rdfs`](owl2-rl-rdf-rules-rdfs.md). More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The rules of section 4.3 (tables 4 to 9), on any RDF graph. The W3C calls them a partial axiomatization of the RDF-Based Semantics. They leave out the axiomatic triples of RDF and RDFS and some entailment rules of RDFS. |
| **Token** | `owl2-rl-rdf-rules` |
| **Address** | `https://ekgf.org/conformance-profiles/owl2-rl-rdf-rules` |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 semantics](../terms.md#group-owl-semantics) |
| **Registered family** | [OWL 2 semantics](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [OWL 2 RDF-Based Semantics](../owl/owl2-rdf-based-semantics.md), [OWL 2 RL/RDF rules with RDFS](../owl/owl2-rl-rdf-rules-rdfs.md) |
| **Requires** | [Datatypes of OWL 2 RL](../rdfs/datatypes-owl2-rl.md) |
| **Also close to it** | [pD\* (ter Horst)](../owl/pd-star.md), [owlrl 7.6.2, OWL 2 RL](../products/compat-owlrl-7.6.2-owlrl.md) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/profile-RL.rdf> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
