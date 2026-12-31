---
title: "SPARQL 1.2 Query"
nav_order: 6
permalink: /sparql12-query/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql12-query"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.2 Query

The **draft** of the next version of the query language. It goes with RDF 1.2. New are:

- patterns for facts about facts (triple terms), and functions for them
- functions for the direction of a text
- a line at the start that says the version
- an exact definition of `EXISTS`.

A product without triple terms can claim [`sparql12-query-basic`](sparql12-query-basic.md). Every query of [`sparql11-query`](sparql11-query.md) is meant to stay valid. Name the date of the draft in a claim. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | SPARQL 1.1 Query plus triple terms, base direction and more. Version label "1.2". |
| **Token** | `sparql12-query` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql12-query` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL query and update](../terms.md#group-sparql-query) |
| **Registered family** | [SPARQL query and update](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SPARQL 1.2 Query Language](https://www.w3.org/TR/2026/WD-sparql12-query-20261222/) (version 1.2, 2026-12-22) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [SPARQL 1.2 Query, basic](../sparql/sparql12-query-basic.md) |
| **Is required by** | [SPARQL 1.2 Update](../sparql/sparql12-update.md), [SPARQL 1.2 Federated Query](../sparql/sparql12-federated-query.md), [SPARQL 1.2 Entailment Regimes](../sparql/sparql12-entailment.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql12>: 248 cases on 28 December 2026, next to those for 1.1 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
