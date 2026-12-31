---
title: "RDFS 1.1"
nav_order: 7
permalink: /rdfs11/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdfs11"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDFS 1.1

This is [`rdfs`](rdfs.md) as the standard RDF 1.1 defines it: which facts follow from classes, subclasses, properties, domains and ranges.

An example. Given are *every mortgage loan is a loan* and *M-20417 is a mortgage loan*. Then *M-20417 is a loan* follows.

Two details for a claim:

- **Datatypes.** Only two are required: plain text, and text with a language. Name the others that your product knows.
- **The endless list.** RDFS has an endless number of facts about the words `rdf:_1`, `rdf:_2` and so on. No product lists them all. Say what yours does.

More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | RDFS entailment of RDF 1.1, with the infinite list of container properties. |
| **Token** | `rdfs11` |
| **Address** | `https://ekgf.org/conformance-profiles/rdfs11` |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.1 RDF entailment](../rdfs/rdf11-rdf-entailment.md), [RDFS entailment (any version)](../rdfs/rdfs.md) |
| **Also close to it** | [owlrl 7.6.2, RDFS](../products/compat-owlrl-7.6.2-rdfs.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-mt>: 24 cases with regime "RDFS" on 28 December 2026; 3 more are in the file but not in its list |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
