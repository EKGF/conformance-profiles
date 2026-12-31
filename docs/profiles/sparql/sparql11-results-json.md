---
title: "SPARQL 1.1 results in JSON"
nav_order: 11
permalink: /sparql11-results-json/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql11-results-json"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 results in JSON

The answer to a `SELECT` query is a table, and to an `ASK` query yes or no. This profile says how to write that answer in JSON, a text format that most programs can read. It keeps all details: whether a value is a name or a text, its language, and its datatype.

The answer to a `CONSTRUCT` query is RDF. For that you need a [format for RDF](../../families/rdf.md). More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Results of SELECT and ASK in JSON. |
| **Token** | `sparql11-results-json` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql11-results-json` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL result formats](../terms.md#group-sparql-results) |
| **Registered family** | [SPARQL result formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Query Results JSON Format](https://www.w3.org/TR/2013/REC-sparql11-results-json-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Format** | <http://www.w3.org/ns/formats/SPARQL_Results_JSON> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11>: folder json-res |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
