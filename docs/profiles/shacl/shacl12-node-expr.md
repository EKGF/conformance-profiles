---
title: "SHACL 1.2 Node Expressions"
nav_order: 11
permalink: /shacl12-node-expr/
grapharch:
  subject: "http://www.w3.org/ns/shacl/profile/node-expr"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.2 Node Expressions

A **node expression** is a small calculation inside a shape: *all loans of this customer*, or *the number of loans that are late*. This **draft** says how to write them and what comes out.

Shapes can use the result, for example to choose what to check or to fill in a value. An optional part, called Dynamic SHACL, lets nearly every number or value in a shape be calculated.

The idea comes from [`shacl10-af`](shacl10-af.md). More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Functions that compute nodes, and constraints that use them. Dynamic SHACL is optional. |
| **Token** | `shacl12-node-expr` |
| **Address** | `http://www.w3.org/ns/shacl/profile/node-expr` (of the publisher of the specification) |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL](../terms.md#group-shacl) |
| **Registered family** | [SHACL](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SHACL 1.2 Node Expressions](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/) (version 1.2, 2026-11-16) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SHACL 1.2 Core](../shacl/shacl12-core.md) |
| **Is a part of** | [SHACL 1.2, all parts](../shacl/shacl12-union.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/node-expr>: 284 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
