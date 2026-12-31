---
title: "SHACL 1.0 SPARQL"
nav_order: 2
permalink: /shacl10-sparql/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/shacl10-sparql"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.0 SPARQL

If the checks of [`shacl10-core`](shacl10-core.md) are not enough, you can write your own as a SPARQL query. This profile is the second part of the standard SHACL of 2017. It has everything of Core, and adds:

- a check in a shape, written as a query
- new kinds of checks, with a name and parameters, that others can use again.

A product needs a query engine for it. That's why some products have only Core. More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Part 2 of the specification: all of SHACL Core plus constraints and constraint components in SPARQL. |
| **Token** | `shacl10-sparql` |
| **Address** | `https://ekgf.org/conformance-profiles/shacl10-sparql` |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL](../terms.md#group-shacl) |
| **Registered family** | [SHACL](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [Shapes Constraint Language (SHACL)](https://www.w3.org/TR/2017/REC-shacl-20170720/#sparql-constraints) (version 1.0, 2017-07-20) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SHACL 1.0 Core](../shacl/shacl10-core.md) |
| **Is required by** | [SHACL Advanced Features](../shacl/shacl10-af.md) |
| **Also close to it** | [pySHACL 0.40.2](../products/compat-pyshacl-0.40.2.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/data-shapes-test-suite/tests/sparql>: 22 cases on 28 December 2026; 1 more is there but not in its list |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
