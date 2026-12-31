---
title: "OWL 2 Mapping to RDF Graphs"
nav_order: 14
permalink: /owl2-rdf-mapping/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/owl2-rdf-mapping"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 Mapping to RDF Graphs

An ontology can be seen as a set of statements or as RDF triples. This standard says exactly how to go from one to the other, and back.

You need it if you read ontologies from RDF files, or if you compare two files in different formats. One statement can become several triples. If one of them is missing, the statement can't be read back.

It is not a format. The formats are, for example, [`rdf11-xml`](../rdf/rdf11-xml.md), [`owl2-functional`](owl2-functional.md) and [`owl2-manchester`](owl2-manchester.md). More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | From an ontology to RDF and back. Needed to compare the syntaxes. |
| **Token** | `owl2-rdf-mapping` |
| **Address** | `https://ekgf.org/conformance-profiles/owl2-rdf-mapping` |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 syntaxes](../terms.md#group-owl-syntax) |
| **Registered family** | [OWL 2 syntaxes](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Mapping to RDF Graphs](https://www.w3.org/TR/2012/REC-owl2-mapping-to-rdf-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/all.rdf>: indirectly |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
