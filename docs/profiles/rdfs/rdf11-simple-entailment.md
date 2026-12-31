---
title: "RDF 1.1 simple entailment"
nav_order: 5
permalink: /rdf11-simple-entailment/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11-simple-entailment"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1 simple entailment

This is [`simple-entailment`](simple-entailment.md) exactly as RDF 1.1 defines it. Nothing follows except what the graph itself says, perhaps with less detail: from *Harbour Property owns Quayside House Ltd* follows *Harbour Property owns something*.

W3C's tests for the meaning of RDF 1.1 have a few cases for this step. Use this name in tests, because it says the version. More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Simple entailment of RDF 1.1. |
| **Token** | `rdf11-simple-entailment` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11-simple-entailment` |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [Simple entailment (any version)](../rdfs/simple-entailment.md) |
| **Has the profiles** | [RDF 1.1 RDF entailment](../rdfs/rdf11-rdf-entailment.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-mt>: 5 cases with regime "simple" on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
