---
title: "SPARQL 1.1 Graph Store HTTP Protocol"
nav_order: 19
permalink: /sparql11-graph-store-protocol/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql11-graph-store-protocol"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 Graph Store HTTP Protocol

This protocol handles whole graphs over the Web: get one, replace one, add to one, delete one. It uses the ordinary commands of the Web and needs no query.

It is simpler than [`sparql11-update`](sparql11-update.md), and it does less: you can't change one fact inside a graph.

W3C's address for the document ends in `sparql11-http-rdf-update`, an older name. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Read and change whole graphs over HTTP. The W3C short name is sparql11-http-rdf-update. |
| **Token** | `sparql11-graph-store-protocol` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql11-graph-store-protocol` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL protocols and services](../terms.md#group-sparql-protocols) |
| **Registered family** | [SPARQL protocols and services](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Graph Store HTTP Protocol](https://www.w3.org/TR/2013/REC-sparql11-http-rdf-update-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11>: folders graph-store-protocol and http-rdf-update |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
