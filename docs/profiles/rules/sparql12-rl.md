---
title: "SPARQL 1.2 RL"
nav_order: 3
permalink: /sparql12-rl/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql12-rl"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.2 RL

A **draft** language for rules on RDF data, with a look like SPARQL:

```text
RULE { ?y ex:ownedBy ?x } WHERE { ?x ex:owns ?y }
```

*If one company owns another, then the other is owned by the first.* A rule can use its own results, and also use "not", calculations, counts and sums. For "not" and for counts the rules must fit in layers, so that each layer is finished before the next one reads it.

It has nothing to do with OWL 2 RL ([`owl2-rl`](../owl/owl2-rl.md)). It is also not a part of SHACL 1.2, which has rules of its own: [`shacl12-inference-rules`](../shacl/shacl12-inference-rules.md). More on the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Rules in a syntax like SPARQL, with recursion, stratified negation, assignment, grouping and aggregates. Not related to OWL 2 RL. |
| **Token** | `sparql12-rl` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql12-rl` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [W3C rule languages](../terms.md#group-rules) |
| **Registered family** | [W3C rule languages](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SPARQL 1.2 RL](https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/) (version 1.2, 2026-12-22) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [SPARQL 1.2 RL, well-formed](../rules/sparql12-rl-well-formed.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/sparql-rl>: 394 cases on 28 December 2026: syntax 212, well-formed rules 86, layers 21, results 75 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
