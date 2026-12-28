---
title: "GraphSON 1.0"
nav_order: 10
permalink: /graphson-1.0/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/graphson-1.0"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# GraphSON 1.0

GraphSON is a way to write graphs and values in JSON, from the open-source project Apache TinkerPop. This is its first version. Types are optional in it, and then it uses the names of the programming language Java.

For new work, look at [`graphson-3.0`](graphson-3.0.md). The versions can't be mixed: a program has to know which one it gets. More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | JSON, with or without the Java class of each value. From Apache TinkerPop. |
| **Token** | `graphson-1.0` |
| **Address** | `https://ekgf.org/conformance-profiles/graphson-1.0` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: formats of a community](../../terms.md#group-lpg-formats) |
| **Status** | [Community specification](../../terms.md#community-specification) |
| **Token is** | [draft](../../terms.md#draft) |
| **Specification** | [TinkerPop IO Reference](https://tinkerpop.apache.org/docs/3.8.3/dev/io/#graphson-1d0) (version 3.8.3, 2026-11-23) |
| **Publisher** | [Apache TinkerPop](../../terms.md#publisher-tinkerpop) |
| **Access** | [free](../../terms.md#free) |
| **Tests** | <https://github.com/apache/tinkerpop/tree/3.8.3/gremlin-test/src/main/resources/org/apache/tinkerpop/gremlin/structure/io/graphson>: example files for all versions together, not a suite; Apache-2.0 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
