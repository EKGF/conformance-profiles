---
title: "SHACL 1.0 Core"
nav_order: 1
permalink: /shacl10-core/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/shacl10-core"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.0 Core

With SHACL Core you describe what RDF data must look like: *every loan has exactly one amount*. A program checks the data and gives a report of what is wrong.

This is the first of the two parts of the standard SHACL of 2017, and the one that nearly every user starts with. It has the usual checks: how many values, of which kind, how long, in which range, and combinations of them.

In a test, say what must be right: the whole report, or only the answer yes or no. More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Part 1 of the specification: targets, shapes, constraints, paths and the validation report. |
| **Token** | `shacl10-core` |
| **Address** | `https://ekgf.org/conformance-profiles/shacl10-core` |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL](../terms.md#group-shacl) |
| **Registered family** | [SHACL](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [Shapes Constraint Language (SHACL)](https://www.w3.org/TR/2017/REC-shacl-20170720/#core-components) (version 1.0, 2017-07-20) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is required by** | [SHACL 1.0 SPARQL](../shacl/shacl10-sparql.md), [SHACL JavaScript Extensions](../shacl/shacl10-js.md) |
| **Also close to it** | [pySHACL 0.40.2](../products/compat-pyshacl-0.40.2.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/data-shapes-test-suite/tests/core>: 98 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
