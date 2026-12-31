---
title: "RIF Core entailment in SPARQL"
nav_order: 2
permalink: /rif-core-entailment/
grapharch:
  subject: "http://www.w3.org/ns/entailment/RIF"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RIF Core entailment in SPARQL

This profile connects two standards: a query in SPARQL that also uses facts that follow from rules in RIF. The data points to a file with rules, and the answers include the conclusions.

It is one of the ways of reasoning in [`sparql11-entailment`](../sparql/sparql11-entailment.md). The language of the rules is [`rif-core`](rif-core.md). More on the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The regime that a query uses with a RIF document. Not the language itself. |
| **Token** | `rif-core-entailment` |
| **Address** | `http://www.w3.org/ns/entailment/RIF` (of the publisher of the specification) |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [W3C rule languages](../terms.md#group-rules) |
| **Registered family** | [W3C rule languages](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Entailment Regimes](https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [RIF Core](../rules/rif-core.md) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11/entailment>: 4 cases use the regime |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
