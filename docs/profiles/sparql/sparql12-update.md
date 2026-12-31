---
title: "SPARQL 1.2 Update"
nav_order: 8
permalink: /sparql12-update/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql12-update"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.2 Update

The **draft** of the next version of the language for changing RDF data. It works like [`sparql11-update`](sparql11-update.md): add, delete, replace, load. New is that you can also use the triple terms of RDF 1.2, in the same way as in [`sparql12-query`](sparql12-query.md).

Name the date of the draft in a claim. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Changes to a graph store. |
| **Token** | `sparql12-update` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql12-update` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL query and update](../terms.md#group-sparql-query) |
| **Registered family** | [SPARQL query and update](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SPARQL 1.2 Update](https://www.w3.org/TR/2026/WD-sparql12-update-20261222/) (version 1.2, 2026-12-22) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SPARQL 1.2 Query](../sparql/sparql12-query.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql12>: 23 cases about Update on 28 December 2026, among those of the query language: correct syntax 18, wrong syntax 2, results 3 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
