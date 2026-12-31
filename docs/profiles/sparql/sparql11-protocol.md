---
title: "SPARQL 1.1 Protocol"
nav_order: 17
permalink: /sparql11-protocol/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql11-protocol"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 Protocol

With this protocol a program sends a query or a change to a service over the Web, and gets the answer back. Because all products do it in the same way, one program can talk to databases of different makers.

A service of this kind is often called a **SPARQL endpoint**. A library that works inside your own program doesn't need this profile.

To test it you need a running service. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Queries and updates over HTTP. |
| **Token** | `sparql11-protocol` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql11-protocol` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL protocols and services](../terms.md#group-sparql-protocols) |
| **Registered family** | [SPARQL protocols and services](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Protocol](https://www.w3.org/TR/2013/REC-sparql11-protocol-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11/protocol> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
