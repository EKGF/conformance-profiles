---
title: "RDF 1.2 simple entailment"
nav_order: 8
permalink: /rdf12-simple-entailment/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf12-simple-entailment"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.2 simple entailment

This is [`simple-entailment`](simple-entailment.md) as the **draft** of RDF 1.2 defines it. New compared with 1.1 are triple terms, facts used as a value. They need rules for what follows when a thing without a name occurs inside them.

Most of W3C's tests for the meaning of RDF 1.2 are about this step. Name the date of the draft in a claim. More on the page [RDFS and what follows](../../families/rdfs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Simple entailment of RDF 1.2. |
| **Token** | `rdf12-simple-entailment` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf12-simple-entailment` |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [RDF 1.2 Semantics](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/) (version 1.2, 2026-12-17) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [Simple entailment (any version)](../rdfs/simple-entailment.md) |
| **Has the profiles** | [RDF 1.2 RDF entailment](../rdfs/rdf12-rdf-entailment.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf12/rdf-semantics>: 19 cases with regime "simple" on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
