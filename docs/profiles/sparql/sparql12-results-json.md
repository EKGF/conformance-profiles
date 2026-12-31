---
title: "SPARQL 1.2 results in JSON"
nav_order: 14
permalink: /sparql12-results-json/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql12-results-json"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.2 results in JSON

The **draft** of the JSON format for the answers of `SELECT` and `ASK` queries. It adds two things to [`sparql11-results-json`](sparql11-results-json.md): a way to write a triple term, a fact used as a value, and the direction of a text.

A program that only knows version 1.1 may not understand those two. Answers without them look the same as before. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Also triple terms and base direction. |
| **Token** | `sparql12-results-json` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql12-results-json` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL result formats](../terms.md#group-sparql-results) |
| **Registered family** | [SPARQL result formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SPARQL 1.2 Query Results JSON Format](https://www.w3.org/TR/2026/WD-sparql12-results-json-20261217/) (version 1.2, 2026-12-17) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Format** | <http://www.w3.org/ns/formats/SPARQL_Results_JSON> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
