---
title: "SHACL 1.2 Core"
nav_order: 6
permalink: /shacl12-core/
grapharch:
  subject: "http://www.w3.org/ns/shacl/profile/core"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.2 Core

The **draft** of the next version of SHACL Core. You describe what RDF data must look like, and get a report of what is wrong. New compared with [`shacl10-core`](shacl10-core.md) are, among other things:

- checks on facts about facts, the new part of RDF 1.2
- choosing what to check by its shape, and not only by its class
- a message and a severity for a single check.

The other parts of SHACL 1.2 build on this one. Name the date of the draft in a claim. More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Shapes, constraints, paths, simple node expressions, report. |
| **Token** | `shacl12-core` |
| **Address** | `http://www.w3.org/ns/shacl/profile/core` (of the publisher of the specification) |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL](../terms.md#group-shacl) |
| **Registered family** | [SHACL](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SHACL 1.2 Core](https://www.w3.org/TR/2026/WD-shacl12-core-20261217/) (version 1.2, 2026-12-17) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is required by** | [SHACL 1.2 SPARQL-Related Features](../shacl/shacl12-sparql.md), [SHACL 1.2 SPARQL, validation](../shacl/shacl12-sparql-validation.md), [SHACL 1.2 SPARQL, node expressions](../shacl/shacl12-sparql-node-expr.md), [SHACL 1.2 SPARQL, custom functions](../shacl/shacl12-sparql-functions.md), [SHACL 1.2 Node Expressions](../shacl/shacl12-node-expr.md), [SHACL 1.2 Inference Rules](../shacl/shacl12-inference-rules.md), [SHACL 1.2 Profiling](../shacl/shacl12-profiling.md) |
| **Is a part of** | [SHACL 1.2, all parts](../shacl/shacl12-union.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/core>: 173 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
