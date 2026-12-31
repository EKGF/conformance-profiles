---
title: "SHACL 1.2 Inference Rules"
nav_order: 12
permalink: /shacl12-inference-rules/
grapharch:
  subject: "http://www.w3.org/ns/shacl/profile/rules"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL 1.2 Inference Rules

With this **draft** a shape can hold rules that add facts. *For every order: total is price times number.* A rule is either a pattern for one fact, or a query in SPARQL. It can have a condition, and a place in the order of rules.

It is new as a document: the first draft is of 17 September 2026. The idea comes from [`shacl10-af`](shacl10-af.md). There is another draft for rules on RDF, without shapes: [`sparql12-rl`](../rules/sparql12-rl.md). More on the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Triple rules, SPARQL rules, conditions, layers and order, and rule templates. |
| **Token** | `shacl12-inference-rules` |
| **Address** | `http://www.w3.org/ns/shacl/profile/rules` (of the publisher of the specification) |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL](../terms.md#group-shacl) |
| **Registered family** | [SHACL](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SHACL 1.2 Inference Rules](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261218/) (version 1.2, 2026-12-18) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [SHACL 1.2 Core](../shacl/shacl12-core.md) |
| **Is a part of** | [SHACL 1.2, all parts](../shacl/shacl12-union.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/inference-rules>: 48 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
