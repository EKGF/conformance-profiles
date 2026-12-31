---
title: "SHACL 1.2 SPARQL, validation"
nav_order: 8
permalink: /shacl12-sparql-validation/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/shacl12-sparql-validation"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.2 SPARQL, validation

A **shape** says what data must look like. SHACL has ready-made checks, such as "exactly one name". With this part of the **draft** of SHACL 1.2 you write a check of your own, as a query in SPARQL. You can give such a check a name and use it again with other values.

It is one of the three parts of [`shacl12-sparql`](shacl12-sparql.md), and the one that most products mean. For version 1.0 see [`shacl10-sparql`](shacl10-sparql.md). More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Constraints and constraint components written in SPARQL. The specification calls such a product a SHACL-SPARQL validation processor. |
| **Token** | `shacl12-sparql-validation` |
| **Address** | `https://ekgf.org/conformance-profiles/shacl12-sparql-validation` |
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
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/sparql>: 89 cases on 28 December 2026, marked SPARQLValidation |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
