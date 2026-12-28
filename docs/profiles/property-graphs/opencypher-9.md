---
title: "openCypher 9"
nav_order: 4
permalink: /opencypher-9/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/opencypher-9"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# openCypher 9

openCypher is a free specification of a query language for property graphs. Neo4j made the language Cypher, and opened this specification so that others could use it too.

```text
MATCH (p:Person)-[:WORKS_FOR]->(s:Shop) RETURN p.name, s.name
```

Version 9, of 15 March 2018, is a complete reference, and it has a large set of open tests. It is a community specification, not a standard. For the standard, see [`gql-2024`](gql-2024.md). For the language of Neo4j's own product, see [`neo4j-cypher-25`](neo4j-cypher-25.md). More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The last version before the project turned towards GQL. |
| **Token** | `opencypher-9` |
| **Address** | `https://ekgf.org/conformance-profiles/opencypher-9` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: languages of a community](../../terms.md#group-lpg-community) |
| **Status** | [Community specification](../../terms.md#community-specification) |
| **Token is** | [stable](../../terms.md#stable) |
| **Specification** | [Cypher Query Language Reference, Version 9](https://s3.amazonaws.com/artifacts.opencypher.org/openCypher9.pdf) (version 9, 2018-03-15) |
| **Publisher** | [openCypher project](../../terms.md#publisher-opencypher) |
| **Access** | [free](../../terms.md#free) |
| **Is replaced by** | [openCypher 2024.3](../property-graphs/opencypher-2024.3.md) |
| **Also close to it** | [Cypher 5 (Neo4j)](../property-graphs/neo4j-cypher-5.md), [GSQL 4.3 (TigerGraph)](../property-graphs/gsql-4.3.md) |
| **Tests** | <https://github.com/opencypher/openCypher/tree/1.0.0-M23/tck>: the TCK of the project itself: 1339 scenarios and 276 outlines in 220 files, 3897 cases when written out, Apache-2.0 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
