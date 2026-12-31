---
title: "SPARQL 1.1 results in CSV and TSV"
nav_order: 12
permalink: /sparql11-results-csv-tsv/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql11-results-csv-tsv"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.1 results in CSV and TSV

Two simple formats for the table that a `SELECT` query gives. **CSV** separates the columns with commas, and **TSV** with tabs. Spreadsheets read both.

Take care with CSV: it keeps only the text of a value. You can no longer see if something was a name, a number or a text, or in which language. TSV does keep that. To pass answers on to a program, [`sparql11-results-json`](sparql11-results-json.md) is often the better choice. More on the page [SPARQL](../../families/sparql.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Results of SELECT in CSV and TSV. |
| **Token** | `sparql11-results-csv-tsv` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql11-results-csv-tsv` |
| **Family** | [SPARQL](../../families/sparql.md) |
| **Group** | [SPARQL result formats](../terms.md#group-sparql-results) |
| **Registered family** | [SPARQL result formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [SPARQL 1.1 Query Results CSV and TSV Formats](https://www.w3.org/TR/2013/REC-sparql11-results-csv-tsv-20130321/) (version 1.1, 2013-03-21) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Format** | <http://www.w3.org/ns/formats/SPARQL_Results_CSV>, <http://www.w3.org/ns/formats/SPARQL_Results_TSV> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/sparql/sparql11>: folder csv-tsv-res |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
