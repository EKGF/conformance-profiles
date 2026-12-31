---
title: Property graphs
parent: The families
nav_order: 9
permalink: /families/property-graphs/
description: "Property graphs: things and connections, both with details. GQL, SQL/PGQ, openCypher, Gremlin and others."
---

# Property graphs

A **property graph** has things and connections, and both can carry details. The things are called **nodes**, the connections **edges** or **relationships**, and the details **properties**.

## The problem

In a table, *Harbour Property owns Quayside House Ltd* is a number in a column. To find every company that is three steps away from Harbour Property, you join the table with itself three times. If you don't know the number of steps, it gets harder. A property graph stores connections as connections, and its languages have a short way to describe a path.

And a connection often has details of its own: *since when* does it own that company, and *how large* is its share?

## An example

![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the details since 2021 and share 100%.](../diagrams/owns-share-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the details since 2021 and share 100%.](../diagrams/owns-share-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the details since 2021 and share 100%.](../diagrams/owns-share-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the details since 2021 and share 100%.](../diagrams/owns-share-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

*Company* is a **label**: it says what kind of thing a node is. In openCypher you ask for it with a pattern that looks like the drawing:

```text
MATCH (a:Company)-[o:OWNS]->(b:Company)
WHERE o.since < 2022
RETURN a.name, b.name
```

Round brackets are nodes, square brackets are the relationship. GQL took over this form with `MATCH` and `RETURN`, the manual of Neo4j says.

In Gremlin you describe a walk through the graph, step by step:

```text
g.V().hasLabel('Company').outE('OWNS').has('since', lt(2022)).inV().values('name')
```

## Four kinds of entries

In this family it matters more than elsewhere *who* made something. Only two names are standards.

| Kind | What it means | Which ones |
| --- | --- | --- |
| **Standard** | Agreed by the standards bodies of many countries, in ISO and IEC | GQL, SQL/PGQ |
| **Community specification** | Open to read and to use. One company or group leads it | openCypher, Gremlin, and most file formats |
| **Language of a product** | One company decides. It documents the language for its users | Neo4j's Cypher, PGQL, GSQL, some CSV formats |
| **Research proposal** | An article with an idea. It can lead to a standard, or not | PG-Schema, PG-Keys, G-CORE, OneGraph |

## The two standards

| | GQL | SQL/PGQ |
| --- | --- | --- |
| What it is | A language of its own for property graphs | A part of SQL |
| The data | Stored as a graph | Stays in tables. You describe which tables are nodes and which are edges |
| Can it change data? | Yes | Its graph patterns only read |
| Official name | [ISO/IEC 39075:2024](https://www.iso.org/standard/76120.html) | [ISO/IEC 9075-16:2023](https://www.iso.org/standard/79473.html) |
| Published | 12 April 2024 | 1 June 2023 |
| Corrections | 31 July 2026 | 3 August 2026 |
| Next edition | In preparation, no date | In preparation, no date |
| Text | You have to buy it | You have to buy it |
| Profiles | [`gql-2024`](../profiles/property-graphs/gql-2024.md), [`gql-2024-minimum`](../profiles/property-graphs/gql-2024-minimum.md) | [`sql-pgq-2023`](../profiles/property-graphs/sql-pgq-2023.md) |

The same committee makes both, and wants a pattern to mean the same in both. Neither is a part of the other.

Because the texts are not free, we have not read them. What we say about their content comes from public pages of others.

### GQL: a minimum and a list of extras

*Second-hand: from the documentation of [Microsoft](https://learn.microsoft.com/en-us/fabric/graph/gql-conformance) and [Neo4j](https://neo4j.com/docs/cypher-manual/current/appendix/gql-conformance/), and the [open tests for GQL](https://github.com/opengql/tck).*

GQL has a **minimum** that every product must support. On top of it there are **optional features**, each with a short code. On 28 December 2026 the public lists of makers had more than 200 of them. So "supports GQL" has at least two parts: the minimum, and a list of codes. A claim without a list says only the minimum, if that.

This site has no profile for each combination. Use [`gql-2024-minimum`](../profiles/property-graphs/gql-2024-minimum.md), and name the codes with it.

The public sources don't agree on one point: which choices a product still has within the minimum. We leave it open here. The text of the standard decides.

## openCypher and Neo4j's Cypher

These two names are often mixed up.

- **Neo4j's Cypher** is the language of one product. Neo4j made it, and Cypher is its trademark. Since June 2025 there are two versions side by side. [`neo4j-cypher-5`](../profiles/property-graphs/neo4j-cypher-5.md) no longer gets new features. [`neo4j-cypher-25`](../profiles/property-graphs/neo4j-cypher-25.md) began as a copy and still grows.
- **openCypher** is a specification that others can use too, with a free text and tests. Its version 9 of 2018 describes a whole language: [`opencypher-9`](../profiles/property-graphs/opencypher-9.md). The newer versions add parts of GQL to it. The latest is 2024.3 of 20 March 2026: [`opencypher-2024.3`](../profiles/property-graphs/opencypher-2024.3.md). The project says that its purpose now is to help makers of products on their way to GQL.

openCypher is not a part of GQL. For example, it has `MERGE`, "find it, or else make it", and GQL has not, according to Neo4j's manual.

## Gremlin

**Gremlin** comes from Apache TinkerPop, an open-source project. It has no specification apart from its documentation and tests. There are three lines:

| Line | State on 28 December 2026 | Profile |
| --- | --- | --- |
| 3.7 | Maintained, 3.7.8 | [`gremlin-3.7`](../profiles/property-graphs/gremlin-3.7.md) |
| 3.8 | Current, 3.8.3 | [`gremlin-3.8`](../profiles/property-graphs/gremlin-3.8.md) |
| 4.0 | Trial version, 4.0.0-beta.4. It can still change | [`gremlin-4.0`](../profiles/property-graphs/gremlin-4.0.md) |

## Languages of products

| Language and profile | Maker | In short |
| --- | --- | --- |
| Neo4j's Cypher [`neo4j-cypher-5`](../profiles/property-graphs/neo4j-cypher-5.md), [`neo4j-cypher-25`](../profiles/property-graphs/neo4j-cypher-25.md) | Neo4j | See above |
| PGQL 2.1 [`pgql-2.1`](../profiles/property-graphs/pgql-2.1.md) | Oracle | Graph patterns in a language based on SQL. 11 April 2025 |
| GSQL 4.3 [`gsql-4.3`](../profiles/property-graphs/gsql-4.3.md) | TigerGraph | A schema, loading and queries in one language |

## File formats

There is no standard format to move a property graph from one product to another. These exist:

| Format | In short | Profile |
| --- | --- | --- |
| GraphML | XML, for graphs of many kinds. Widely known, but it can't hold everything that a property graph can | [`graphml-1.1`](../profiles/property-graphs/graphml-1.1.md) |
| GraphSON | JSON, from TinkerPop. The versions differ in how they write types | [`graphson-1.0`](../profiles/property-graphs/graphson-1.0.md) to [`graphson-4.0`](../profiles/property-graphs/graphson-4.0.md) |
| GraphBinary | Compact, for messages between programs, from TinkerPop | [`graphbinary-1.0`](../profiles/property-graphs/graphbinary-1.0.md), [`graphbinary-4.0`](../profiles/property-graphs/graphbinary-4.0.md) |
| PG Format, PG-JSON, PG-JSONL | One model in three forms: text, JSON, and JSON per line | [`pg-format-1.0`](../profiles/property-graphs/pg-format-1.0.md), [`pg-json-1.0`](../profiles/property-graphs/pg-json-1.0.md), [`pg-jsonl-1.0`](../profiles/property-graphs/pg-jsonl-1.0.md) |
| YARS-PG | Text | [`yars-pg-5.0`](../profiles/property-graphs/yars-pg-5.0.md) |
| JSON Graph Format | JSON for any graph, without labels and properties as such | [`jgf-2`](../profiles/property-graphs/jgf-2.md) |
| CSV | Tables of nodes and edges. Each product has its own headers | [`neo4j-import-csv`](../profiles/property-graphs/neo4j-import-csv.md), [`neptune-opencypher-csv`](../profiles/property-graphs/neptune-opencypher-csv.md), [`neptune-gremlin-csv`](../profiles/property-graphs/neptune-gremlin-csv.md) |

openCypher itself defines no CSV format. "openCypher CSV" is a name that Amazon uses.

## No common model

Before you compare two products, ask what *their* property graph can do. They differ in these points:

- Can a node have several labels? Can an edge have none?
- Must every edge have a direction?
- Can a property have several values, or properties of its own?
- Which kinds of values are allowed?

So this list has no profile "property graph". The model comes with the language or the format.

## Ideas from research

These articles have no profile here, but they explain where the field is going.

| Proposal | Date | The idea |
| --- | --- | --- |
| [PG-Schema](https://arxiv.org/abs/2211.10962) | 2022, last version 8 July 2023 | Types and rules that a property graph must follow, comparable to a database schema |
| [PG-Keys](https://ldbcouncil.org/docs/papers/pg-keys.pdf) | June 2021 | How to say which properties identify a thing. PG-Schema builds on it |
| [G-CORE](https://arxiv.org/abs/1712.01550) | December 2017 | A query takes graphs and gives a graph, and a path is a thing in the data |
| [OneGraph](https://arxiv.org/abs/2110.13348) | 26 October 2021 | One model for RDF and property graphs together |

## The tests

| For | Tests | Who made them |
| --- | --- | --- |
| GQL | [About 200 cases](https://github.com/opengql/tck), unfinished | A working group of the Graph Data Council (before: LDBC). Not from ISO |
| SQL/PGQ | None found in public | |
| openCypher | [3,897 cases](https://github.com/opencypher/openCypher/tree/2024.3/tck), if every example in a table counts as one | The project itself. The parts taken from GQL have no tests yet |
| Gremlin | [2,095 scenarios](https://github.com/apache/tinkerpop/tree/3.8.3/gremlin-test) for 3.8.3 | The project itself |
| PG Format | [88 files](https://github.com/pg-format/pg-test-suite) | The authors |

The Graph Data Council also has well-known benchmarks. They measure speed, not whether a product follows a standard. That's why they are not in this list.

Next: [how property graphs and RDF compare](two-kinds-of-graphs.md).
