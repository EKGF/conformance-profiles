---
title: "SPARQL 1.1 Federated Query"
nav_order: 4
permalink: /sparql11-federated-query/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql11-federated-query"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 Federated Query

With the word `SERVICE` a query can ask another service on the Web, and combine its answer with your own data. *Take my customers, and get their owners from the service of the company register.*

Think about safety and speed before you allow it. Your product sends requests to an address in the query, and has to wait for the answer.

It is an extension of [`sparql11-query`](sparql11-query.md). More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | SERVICE. |
| **Token** | `sparql11-federated-query` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql11-federated-query` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL query and update](../terms.md#group-sparql-query) |
| **Registered family** | [SPARQL query and update](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Federated Query](https://www.w3.org/TR/2013/REC-sparql11-federated-query-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SPARQL 1.1 Query](../sparql/sparql11-query.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11>: folders service and syntax-fed |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
