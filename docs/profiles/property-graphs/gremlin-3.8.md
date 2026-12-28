---
title: "Gremlin 3.8"
nav_order: 7
permalink: /gremlin-3.8/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/gremlin-3.8"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Gremlin 3.8

Gremlin is a language for property graphs from the open-source project Apache TinkerPop. You describe a walk through the graph, step by step:

```text
g.V().has('name', 'Ada').out('WORKS_FOR').values('name')
```

This is the current line. The older one is [`gremlin-3.7`](gremlin-3.7.md), and [`gremlin-4.0`](gremlin-4.0.md) is being prepared.

There is no specification apart from the project's documentation and tests. The project asks makers of databases to run those tests. Some only count if a database has a certain ability, such as several values for one property. A claim should name those abilities. More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The traversal language of Apache TinkerPop, current stable line. |
| **Token** | `gremlin-3.8` |
| **Address** | `https://ekgf.org/conformance-profiles/gremlin-3.8` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: languages of a community](../../terms.md#group-lpg-community) |
| **Status** | [Community specification](../../terms.md#community-specification) |
| **Token is** | [stable](../../terms.md#stable) |
| **Specification** | [TinkerPop Documentation](https://tinkerpop.apache.org/docs/3.8.3/reference/) (version 3.8.3, 2026-11-23) |
| **Publisher** | [Apache TinkerPop](../../terms.md#publisher-tinkerpop) |
| **Access** | [free](../../terms.md#free) |
| **Is close to** | [Gremlin 3.7](../property-graphs/gremlin-3.7.md) |
| **Also close to it** | [Gremlin 4.0 (beta)](../property-graphs/gremlin-4.0.md) |
| **Options of a claim** | [features of a graph in Gremlin](../../terms.md#options-gremlin-features) |
| **Tests** | <https://github.com/apache/tinkerpop/tree/3.8.3/gremlin-test>: 2095 scenarios in 159 files, Apache-2.0 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
