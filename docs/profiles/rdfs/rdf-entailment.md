---
title: "RDF entailment (any version)"
nav_order: 2
permalink: /rdf-entailment/
grapharch:
  subject: "http://www.w3.org/ns/entailment/RDF"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF entailment (any version)

This is the second step of what follows from RDF data. It adds the meaning of a few words of RDF itself. For example, from *Harbour Property owns Quayside House Ltd* follows that "owns" is a property.

Few people need this step by itself. It is the ground on which [`rdfs`](rdfs.md) is built.

This profile has no version. For tests use [`rdf11-rdf-entailment`](rdf11-rdf-entailment.md) or [`rdf12-rdf-entailment`](rdf12-rdf-entailment.md). More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Simple entailment plus the RDF vocabulary and the datatypes that RDF requires. The IRI has no version; the specification named here is the current Recommendation. |
| **Token** | `rdf-entailment` |
| **Address** | `http://www.w3.org/ns/entailment/RDF` (of the publisher of the specification) |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [Simple entailment (any version)](../rdfs/simple-entailment.md) |
| **Has the profiles** | [RDFS entailment (any version)](../rdfs/rdfs.md), [RDF 1.1 RDF entailment](../rdfs/rdf11-rdf-entailment.md), [RDF 1.2 RDF entailment](../rdfs/rdf12-rdf-entailment.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
