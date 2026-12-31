---
title: "SPARQL 1.1 Entailment Regimes"
nav_order: 5
permalink: /sparql11-entailment/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql11-entailment"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 Entailment Regimes

Normally SPARQL finds only the facts that are in the data. This profile says how a query can also use facts that *follow*, for example that M-20417 is a loan because it is a mortgage loan.

It describes several ways of reasoning, called **regimes**: RDF, RDFS, datatypes, OWL 2 with either of its two meanings, and rules in RIF. A claim or a test has to name the regime, for example *`sparql11-entailment` with [`rdfs`](../rdfs/rdfs.md)*. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Queries whose answers use entailment: RDF, RDFS, D, OWL Direct, OWL RDF-Based and RIF Core. A test also names its regime. |
| **Token** | `sparql11-entailment` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql11-entailment` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL query and update](../terms.md#group-sparql-query) |
| **Registered family** | [SPARQL query and update](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Entailment Regimes](https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SPARQL 1.1 Query](../sparql/sparql11-query.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11/entailment> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
