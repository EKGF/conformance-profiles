---
title: "Datatypes that RDF 1.1 requires"
nav_order: 12
permalink: /datatypes-rdf11/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datatypes-rdf11"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datatypes that RDF 1.1 requires

A **datatype** says what kind of value a text stands for: a number, a date, plain text. This profile is the smallest set that a program for RDF 1.1 has to know as soon as it draws conclusions: plain text (`xsd:string`) and text with a language (`rdf:langString`).

It isn't a language or a way of reasoning. Use it to complete a claim: *[`rdfs11`](rdfs11.md) with `datatypes-rdf11`* means that nothing follows about numbers and dates.

## Facts

| Fact | Value |
| --- | --- |
| **In short** | xsd:string, rdf:langString. |
| **Token** | `datatypes-rdf11` |
| **Address** | `https://ekgf.org/conformance-profiles/datatypes-rdf11` |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDFS and entailment](../terms.md#group-entailment) |
| **Registered family** | [RDFS and entailment](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
