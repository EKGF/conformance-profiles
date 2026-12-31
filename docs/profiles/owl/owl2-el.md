---
title: "OWL 2 EL"
nav_order: 3
permalink: /owl2-el/
grapharch:
  subject: "http://www.w3.org/ns/owl-profile/EL"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 EL

This size of OWL 2 is made for very large vocabularies. Large lists of medical terms use this part of the language. A program can work out the whole order of the classes in a time that grows moderately with the size.

You can say *a mortgage loan is a loan that is secured by some building*. You can't say "not", "or", or that one relation is the opposite direction of another.

For what follows, add [`owl2-direct-semantics`](owl2-direct-semantics.md). The other small sizes are [`owl2-ql`](owl2-ql.md) and [`owl2-rl`](owl2-rl.md). More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | A part of OWL 2 DL for ontologies with very many classes and properties. |
| **Token** | `owl2-el` |
| **Address** | `http://www.w3.org/ns/owl-profile/EL` (of the publisher of the specification) |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 language](../terms.md#group-owl-language) |
| **Registered family** | [OWL 2 language](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [OWL 2 DL](../owl/owl2-dl.md) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/profile-EL.rdf>: 67 approved cases |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
