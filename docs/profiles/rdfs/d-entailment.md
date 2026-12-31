---
title: "Datatype entailment (any version)"
nav_order: 4
permalink: /d-entailment/
grapharch:
  subject: "http://www.w3.org/ns/entailment/D"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datatype entailment (any version)

The texts `"1"` and `"01"` are different, but as whole numbers they are the same. This profile is about conclusions of that sort, for the **datatypes** that a program knows: numbers, dates and so on.

The letter D stands for the set of datatypes. *You* choose it. So a claim or test with this profile must always list them, or name a set such as [`datatypes-owl2-rl`](datatypes-owl2-rl.md). More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Entailment with a set D of recognized datatypes. D is a parameter, so a test has to name it. The IRI has no version; the specification named here is the current Recommendation. |
| **Token** | `d-entailment` |
| **Address** | `http://www.w3.org/ns/entailment/D` (of the publisher of the specification) |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [Simple entailment (any version)](../rdfs/simple-entailment.md) |
| **Options of a claim** | [recognized datatypes](../terms.md#options-recognized-datatypes) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
