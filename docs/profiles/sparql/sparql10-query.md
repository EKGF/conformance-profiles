---
title: "SPARQL 1.0 Query"
nav_order: 1
permalink: /sparql10-query/
grapharch:
  subject: "http://www.w3.org/ns/sparql-service-description#SPARQL10Query"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.0 Query

The first version of the language to ask questions of RDF data, a standard since 15 January 2008. It has patterns, `OPTIONAL`, `UNION`, `FILTER`, named graphs, and the four forms of a query. It can't count, it has no question inside a question, and it can't change data.

Here it means the language of 1.0 over RDF 1.1. The text of 2008 is about the older RDF, but the W3C changed its tests to fit RDF 1.1. In RDF 1.1, for example, `"Ada"` and `"Ada"^^xsd:string` are the same value.

A product that has [`sparql11-query`](sparql11-query.md) doesn't need this claim as well: version 1.1 adds to 1.0. The profile is useful to say from which version a test comes. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The first version: queries only, without counting, subqueries and paths. Its tests are over RDF 1.1. |
| **Token** | `sparql10-query` |
| **Address** | `http://www.w3.org/ns/sparql-service-description#SPARQL10Query` (of the publisher of the specification) |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL query and update](../terms.md#group-sparql-query) |
| **Registered family** | [SPARQL query and update](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SPARQL Query Language for RDF](https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/) (version 1.0, 2008-01-15) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [SPARQL 1.1 Query](../sparql/sparql11-query.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql10>: 484 cases on 28 December 2026: results 285, syntax 199 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
