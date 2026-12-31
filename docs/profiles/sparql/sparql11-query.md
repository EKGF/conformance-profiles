---
title: "SPARQL 1.1 Query"
nav_order: 2
permalink: /sparql11-query/
grapharch:
  subject: "http://www.w3.org/ns/sparql-service-description#SPARQL11Query"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 Query

This is the language to ask questions of RDF data. You describe a pattern with gaps, and the product fills them in. The four forms are `SELECT` (a table), `ASK` (yes or no), `CONSTRUCT` (new RDF) and `DESCRIBE` (what the product thinks is useful).

It is the part that people mostly mean by "SPARQL". Changing data is another profile, [`sparql11-update`](sparql11-update.md), and so is asking over the Web, [`sparql11-protocol`](sparql11-protocol.md).

A claim should name the exceptions, for example functions that are missing. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | SELECT, ASK, CONSTRUCT and DESCRIBE. |
| **Token** | `sparql11-query` |
| **Address** | `http://www.w3.org/ns/sparql-service-description#SPARQL11Query` (of the publisher of the specification) |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL query and update](../terms.md#group-sparql-query) |
| **Registered family** | [SPARQL query and update](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Query Language](https://www.w3.org/TR/2013/REC-sparql11-query-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [SPARQL 1.2 Query, basic](../sparql/sparql12-query-basic.md) |
| **Has the profiles** | [SPARQL 1.0 Query](../sparql/sparql10-query.md) |
| **Is required by** | [SPARQL 1.1 Update](../sparql/sparql11-update.md), [SPARQL 1.1 Federated Query](../sparql/sparql11-federated-query.md), [SPARQL 1.1 Entailment Regimes](../sparql/sparql11-entailment.md) |
| **Also close to it** | [rdflib 7.6.0](../products/compat-rdflib-7.6.0.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
