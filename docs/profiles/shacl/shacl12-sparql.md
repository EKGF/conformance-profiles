---
title: "SHACL 1.2 SPARQL-Related Features"
nav_order: 7
permalink: /shacl12-sparql/
grapharch:
  subject: "http://www.w3.org/ns/shacl/profile/sparql"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.2 SPARQL-Related Features

The **draft** of the part of SHACL 1.2 that uses SPARQL. You can write a query for a check, for a calculated value, or for a function.

These are three abilities, and a product can have one without the others. So name the ones that you mean. For version 1.0 see [`shacl10-sparql`](shacl10-sparql.md) and [`shacl10-af`](shacl10-af.md). More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Three parts that a processor can have separately. The W3C test suite calls them SPARQLValidation, SPARQLNodeExpr and SPARQLCustomFunctions. |
| **Token** | `shacl12-sparql` |
| **Address** | `http://www.w3.org/ns/shacl/profile/sparql` (of the publisher of the specification) |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL](../terms.md#group-shacl) |
| **Registered family** | [SHACL](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SHACL 1.2 SPARQL-Related Features](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261119/) (version 1.2, 2026-11-19) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SHACL 1.2 Core](../shacl/shacl12-core.md) |
| **Has the parts** | [SHACL 1.2 SPARQL, validation](../shacl/shacl12-sparql-validation.md), [SHACL 1.2 SPARQL, node expressions](../shacl/shacl12-sparql-node-expr.md), [SHACL 1.2 SPARQL, custom functions](../shacl/shacl12-sparql-functions.md) |
| **Is a part of** | [SHACL 1.2, all parts](../shacl/shacl12-union.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/sparql>: 100 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
