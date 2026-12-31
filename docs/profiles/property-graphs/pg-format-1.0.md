---
title: "PG Format 1.0"
nav_order: 16
permalink: /pg-format-1.0/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/pg-format-1.0"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# PG Format 1.0

A short text form for property graphs, one node or edge on a line:

```text
harbour :Company name:"Harbour Property"
quayside :Company name:"Quayside House Ltd"
harbour -> quayside :OWNS since:2021
```

Its specification also describes a model of a property graph that is meant to be wide enough for the common databases. It has two sister formats in JSON: [`pg-json-1.0`](pg-json-1.0.md) and [`pg-jsonl-1.0`](pg-jsonl-1.0.md).

It is the work of two authors, from September 2024, with an open set of tests. More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Property graphs as text. The specification also defines the data model. |
| **Token** | `pg-format-1.0` |
| **Address** | `https://ekgf.org/conformance-profiles/pg-format-1.0` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: formats of a community](../terms.md#group-lpg-formats) |
| **Status** | [Community specification](../terms.md#community-specification) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [Property Graph Exchange Format (PG)](https://pg-format.github.io/specification/#pg-format) (version 1.0.0, 2024-09-30) |
| **Publisher** | [PG Format project](../terms.md#publisher-pg-format) |
| **Access** | [free](../terms.md#free) |
| **Also close to it** | [PG-JSON 1.0](../property-graphs/pg-json-1.0.md) |
| **Tests** | <https://github.com/pg-format/pg-test-suite>: by the authors: 37 valid and 42 invalid documents and 9 examples, CC0-1.0 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
