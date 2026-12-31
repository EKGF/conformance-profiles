---
title: "Simple entailment (any version)"
nav_order: 1
permalink: /simple-entailment/
grapharch:
  subject: "http://www.w3.org/ns/entailment/Simple"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Simple entailment (any version)

**Entailment** means: what follows from the facts. This is the smallest form of it. Nothing follows except what the graph itself says, perhaps with less detail.

From *Harbour Property owns Quayside House Ltd* follows *Harbour Property owns something*. That's all. If the data says that M-20417 is a mortgage loan, and that every mortgage loan is a loan, it still does not follow that M-20417 is a loan. For that you need [`rdfs`](rdfs.md).

This profile has no version. If you test, use [`rdf11-simple-entailment`](rdf11-simple-entailment.md) or [`rdf12-simple-entailment`](rdf12-simple-entailment.md). More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Blank nodes mean "something", and nothing else follows. The other regimes extend it. The IRI has no version; the specification named here is the current Recommendation. |
| **Token** | `simple-entailment` |
| **Address** | `http://www.w3.org/ns/entailment/Simple` (of the publisher of the specification) |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [RDF entailment (any version)](../rdfs/rdf-entailment.md), [Datatype entailment (any version)](../rdfs/d-entailment.md), [RDF 1.1 simple entailment](../rdfs/rdf11-simple-entailment.md), [RDF 1.2 simple entailment](../rdfs/rdf12-simple-entailment.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
