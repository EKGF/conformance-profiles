---
title: "RDFS entailment (any version)"
nav_order: 3
permalink: /rdfs/
grapharch:
  subject: "http://www.w3.org/ns/entailment/RDFS"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDFS entailment (any version)

With RDFS you say how words relate: *every mortgage loan is a loan*, or *whoever is a borrower is a customer*. This profile says which new facts follow from that.

RDFS is not made for finding errors. If something is odd, it draws an odd conclusion. For checks there is [SHACL](../../families/shacl.md).

This profile has no version. For tests use [`rdfs11`](rdfs11.md) or [`rdfs12`](rdfs12.md). More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | RDF entailment plus classes, properties, domains and ranges, with the axiomatic triples. The IRI has no version; the specification named here is the current Recommendation. |
| **Token** | `rdfs` |
| **Address** | `http://www.w3.org/ns/entailment/RDFS` (of the publisher of the specification) |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF entailment (any version)](../rdfs/rdf-entailment.md) |
| **Has the profiles** | [RDFS 1.1](../rdfs/rdfs11.md), [RDFS 1.2](../rdfs/rdfs12.md), [OWL 2 RDF-Based Semantics](../owl/owl2-rdf-based-semantics.md), [OWL 2 RL/RDF rules with RDFS](../owl/owl2-rl-rdf-rules-rdfs.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
