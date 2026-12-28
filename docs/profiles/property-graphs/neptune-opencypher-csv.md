---
title: "openCypher CSV of Amazon Neptune"
nav_order: 26
permalink: /neptune-opencypher-csv/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/neptune-opencypher-csv"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# openCypher CSV of Amazon Neptune

CSV files are simple tables. The database Amazon Neptune can load a graph from them, with special words in the headers, such as `:ID` and `:START_ID`.

The name is from Amazon. The openCypher project itself defines no CSV format. The headers look like those of [`neo4j-import-csv`](neo4j-import-csv.md), but don't count on the files being the same. The same product has a second CSV format: [`neptune-gremlin-csv`](neptune-gremlin-csv.md). More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | CSV files with headers such as :ID and :START\_ID. The name is from Amazon; openCypher itself defines no CSV form. |
| **Token** | `neptune-opencypher-csv` |
| **Address** | `https://ekgf.org/conformance-profiles/neptune-opencypher-csv` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: languages and formats of a product](../../terms.md#group-lpg-products) |
| **Status** | [file format of a product](../../terms.md#product-format) |
| **Token is** | [draft](../../terms.md#draft) |
| **Specification** | [Amazon Neptune User Guide: Load format for openCypher data](https://docs.aws.amazon.com/neptune/latest/userguide/bulk-load-tutorial-format-opencypher.html) |
| **Publisher** | [Amazon Web Services](../../terms.md#publisher-amazon) |
| **Access** | [free](../../terms.md#free) |
| **Is close to** | [CSV for neo4j-admin import](../property-graphs/neo4j-import-csv.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
