---
title: "SHACL 1.2 SPARQL, node expressions"
nav_order: 9
permalink: /shacl12-sparql-node-expr/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/shacl12-sparql-node-expr"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.2 SPARQL, node expressions

A **node expression** is a small calculation inside a shape. With this part of the **draft** of SHACL 1.2 you write such a calculation in SPARQL. The result can be a value to check, or the things that a shape is for.

It is one of the three parts of [`shacl12-sparql`](shacl12-sparql.md). The calculations that need no SPARQL are in [`shacl12-node-expr`](shacl12-node-expr.md). More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Node expressions written as a SPARQL query or expression. The specification calls such a product a SPARQL node expression processor. |
| **Token** | `shacl12-sparql-node-expr` |
| **Address** | `https://ekgf.org/conformance-profiles/shacl12-sparql-node-expr` |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL](../terms.md#group-shacl) |
| **Registered family** | [SHACL](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SHACL 1.2 SPARQL-Related Features](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261119/) (version 1.2, 2026-11-19) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SHACL 1.2 Core](../shacl/shacl12-core.md) |
| **Is a part of** | [SHACL 1.2 SPARQL-Related Features](../shacl/shacl12-sparql.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/sparql>: 5 cases on 28 December 2026, marked SPARQLNodeExpr |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
