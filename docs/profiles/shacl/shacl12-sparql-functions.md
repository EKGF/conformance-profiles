---
title: "SHACL 1.2 SPARQL, custom functions"
nav_order: 10
permalink: /shacl12-sparql-functions/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/shacl12-sparql-functions"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.2 SPARQL, custom functions

With this part of the **draft** of SHACL 1.2 you make a function of your own, such as "the full name of a person". You write it once in SPARQL, inside your shapes. After that, queries can use it like a built-in function.

It is one of the three parts of [`shacl12-sparql`](shacl12-sparql.md). In version 1.0, functions are in [`shacl10-af`](shacl10-af.md). More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Functions of your own, written in SPARQL. The specification calls such a product a SPARQL custom function processor. |
| **Token** | `shacl12-sparql-functions` |
| **Address** | `https://ekgf.org/conformance-profiles/shacl12-sparql-functions` |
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
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/sparql>: 5 cases on 28 December 2026, marked SPARQLCustomFunctions |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
