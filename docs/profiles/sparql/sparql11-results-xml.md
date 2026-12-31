---
title: "SPARQL 1.1 results in XML"
nav_order: 13
permalink: /sparql11-results-xml/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql11-results-xml"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 results in XML

This profile says how to write the answer of a `SELECT` or `ASK` query in XML. Like the JSON format it keeps all details, such as the language and the datatype of a value.

It is the oldest of the formats for answers. Choose it if your tools already work with XML. Otherwise see [`sparql11-results-json`](sparql11-results-json.md). More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Results of SELECT and ASK in XML. |
| **Token** | `sparql11-results-xml` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql11-results-xml` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL result formats](../terms.md#group-sparql-results) |
| **Registered family** | [SPARQL result formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL Query Results XML Format](https://www.w3.org/TR/2013/REC-rdf-sparql-XMLres-20130321/) (version second edition, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Format** | <http://www.w3.org/ns/formats/SPARQL_Results_XML> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11>: no folder of its own; query cases use it for their results |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
