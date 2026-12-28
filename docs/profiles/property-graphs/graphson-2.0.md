---
title: "GraphSON 2.0"
nav_order: 11
permalink: /graphson-2.0/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/graphson-2.0"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# GraphSON 2.0

The second version of GraphSON, the JSON format of Apache TinkerPop. It writes the type next to a single value: *this is a whole number of 32 bits*. Lists and maps are still ordinary JSON without a type of their own. That is what [`graphson-3.0`](graphson-3.0.md) adds. More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | JSON with types for single values. From Apache TinkerPop. |
| **Token** | `graphson-2.0` |
| **Address** | `https://ekgf.org/conformance-profiles/graphson-2.0` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: formats of a community](../../terms.md#group-lpg-formats) |
| **Status** | [Community specification](../../terms.md#community-specification) |
| **Token is** | [draft](../../terms.md#draft) |
| **Specification** | [TinkerPop IO Reference](https://tinkerpop.apache.org/docs/3.8.3/dev/io/#graphson-2d0) (version 3.8.3, 2026-11-23) |
| **Publisher** | [Apache TinkerPop](../../terms.md#publisher-tinkerpop) |
| **Access** | [free](../../terms.md#free) |
| **Tests** | <https://github.com/apache/tinkerpop/tree/3.8.3/gremlin-test/src/main/resources/org/apache/tinkerpop/gremlin/structure/io/graphson>: example files for all versions together, not a suite; Apache-2.0 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
