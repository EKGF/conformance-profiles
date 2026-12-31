---
title: "RDF 1.1 RDF entailment"
nav_order: 6
permalink: /rdf11-rdf-entailment/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11-rdf-entailment"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1 RDF entailment

This is [`rdf-entailment`](rdf-entailment.md) as RDF 1.1 defines it: simple conclusions, and the meaning of a few words of RDF itself.

Every program for this profile knows two datatypes: plain text, and text with a language. All others are a choice, so name them in a claim or a test. More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Always recognizes xsd:string and rdf:langString. |
| **Token** | `rdf11-rdf-entailment` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11-rdf-entailment` |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.1 simple entailment](../rdfs/rdf11-simple-entailment.md), [RDF entailment (any version)](../rdfs/rdf-entailment.md) |
| **Has the profiles** | [RDFS 1.1](../rdfs/rdfs11.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-mt>: 19 cases with regime "RDF" on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
