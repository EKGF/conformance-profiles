---
title: "CSV for neo4j-admin import"
nav_order: 25
permalink: /neo4j-import-csv/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/neo4j-import-csv"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# CSV for neo4j-admin import

CSV files are simple tables. The database Neo4j can load a graph from them, with special words in the headers: `:ID` for the name of a node, `:LABEL` for its kind, and `:START_ID` and `:END_ID` for the two ends of a relationship.

It is the format of one product, and it has no version of its own. So name the release of Neo4j in a claim. Amazon Neptune has a similar format: [`neptune-opencypher-csv`](neptune-opencypher-csv.md). More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | CSV files with headers such as :ID, :LABEL, :START\_ID, :END\_ID and :TYPE. The format has no version of its own. |
| **Token** | `neo4j-import-csv` |
| **Address** | `https://ekgf.org/conformance-profiles/neo4j-import-csv` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: languages and formats of a product](../../terms.md#group-lpg-products) |
| **Status** | [file format of a product](../../terms.md#product-format) |
| **Token is** | [draft](../../terms.md#draft) |
| **Specification** | [Neo4j Operations Manual: Full data import](https://neo4j.com/docs/operations-manual/current/tutorial/neo4j-admin-import/) |
| **Publisher** | [Neo4j](../../terms.md#publisher-neo4j) |
| **Access** | [free](../../terms.md#free) |
| **Also close to it** | [openCypher CSV of Amazon Neptune](../property-graphs/neptune-opencypher-csv.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
