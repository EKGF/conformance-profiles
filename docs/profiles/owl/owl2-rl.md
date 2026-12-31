---
title: "OWL 2 RL"
nav_order: 5
permalink: /owl2-rl/
grapharch:
  subject: "http://www.w3.org/ns/owl-profile/RL"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 RL

This size of OWL 2 is made for programs that work with rules: *if this, then that*. It allows everything that such rules can handle.

It says which **ontologies** are allowed. It doesn't say which rules a product has. When a product "supports OWL RL", people mostly mean the ready-made rules, and those are a profile of their own: [`owl2-rl-rdf-rules`](owl2-rl-rdf-rules.md).

It has nothing to do with SPARQL 1.2 RL ([`sparql12-rl`](../rules/sparql12-rl.md)), a language for writing rules. More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | A part of OWL 2 DL that rules can process. It says which ontologies are allowed, not what follows from them: see owl2-rl-rdf-rules for that. |
| **Token** | `owl2-rl` |
| **Address** | `http://www.w3.org/ns/owl-profile/RL` (of the publisher of the specification) |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 language](../terms.md#group-owl-language) |
| **Registered family** | [OWL 2 language](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [OWL 2 DL](../owl/owl2-dl.md) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/profile-RL.rdf>: 70 approved cases |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
