---
title: "JSON Graph Format 2"
nav_order: 20
permalink: /jgf-2/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/jgf-2"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# JSON Graph Format 2

JSON Graph Format is a small, general way to write a graph in JSON: nodes, edges, and a free place for further data, called metadata.

It isn't made for property graphs in particular. Labels and properties have no fixed place, so two programs can read the same file and still disagree about them. If that matters, see [`pg-json-1.0`](pg-json-1.0.md). More on the page [Property graphs](../../families/property-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Any graph in JSON, with free metadata. It has no labels and properties as such. The schema calls itself 2.1. |
| **Token** | `jgf-2` |
| **Address** | `https://ekgf.org/conformance-profiles/jgf-2` |
| **Family** | [Property graphs](../../families/property-graphs.md) |
| **Group** | [Property graphs: formats of a community](../../terms.md#group-lpg-formats) |
| **Status** | [Community specification](../../terms.md#community-specification) |
| **Token is** | [draft](../../terms.md#draft) |
| **Specification** | [JSON Graph Format Specification](https://github.com/jsongraph/json-graph-specification) (version 2) |
| **Publisher** | [JSON Graph Format project](../../terms.md#publisher-json-graph) |
| **Access** | [free](../../terms.md#free) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
