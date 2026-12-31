---
title: "SPARQL 1.1 Update"
nav_order: 3
permalink: /sparql11-update/
grapharch:
  subject: "http://www.w3.org/ns/sparql-service-description#SPARQL11Update"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 Update

With this language you change RDF data: add facts, delete them, or replace them by a pattern. You can also load a file, or empty a whole graph.

```sparql
PREFIX ex: <http://example.org/>
DELETE { ?x ex:owns ex:quayside }
INSERT { ex:newOwner ex:owns ex:quayside }
WHERE  { ?x ex:owns ex:quayside }
```

It uses the patterns of [`sparql11-query`](sparql11-query.md), so a product needs both. A product that only reads can leave Update out. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Changes to a graph store. |
| **Token** | `sparql11-update` |
| **Address** | `http://www.w3.org/ns/sparql-service-description#SPARQL11Update` (of the publisher of the specification) |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL query and update](../terms.md#group-sparql-query) |
| **Registered family** | [SPARQL query and update](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Update](https://www.w3.org/TR/2013/REC-sparql11-update-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SPARQL 1.1 Query](../sparql/sparql11-query.md) |
| **Also close to it** | [rdflib 7.6.0](../products/compat-rdflib-7.6.0.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11>: basic-update, delete\*, add, move, copy, clear, drop, syntax-update-\* |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
