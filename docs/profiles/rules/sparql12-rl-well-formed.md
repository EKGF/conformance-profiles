---
title: "SPARQL 1.2 RL, well-formed"
nav_order: 4
permalink: /sparql12-rl-well-formed/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql12-rl-well-formed"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.2 RL, well-formed

The **draft** of SPARQL 1.2 RL has two conditions for a set of rules. This is the first. It looks at each rule alone: a variable must get its value before the rule uses it.

```text
RULE { ?p ex:pays ?price } WHERE { ?p ex:buys ?thing }
```

This rule is written correctly, but nothing says what `?price` is. So it isn't well-formed, and the draft doesn't say what its results are.

The second condition is [`sparql12-rl-stratified`](sparql12-rl-stratified.md). The language itself is [`sparql12-rl`](sparql12-rl.md). More on the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Rules in which each variable has a value before it is used, and each blank node stays in one pattern (section 4.2). |
| **Token** | `sparql12-rl-well-formed` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql12-rl-well-formed` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [W3C rule languages](../terms.md#group-rules) |
| **Registered family** | [W3C rule languages](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SPARQL 1.2 RL](https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/) (version 1.2, 2026-12-22) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [SPARQL 1.2 RL](../rules/sparql12-rl.md) |
| **Has the profiles** | [SPARQL 1.2 RL, stratified](../rules/sparql12-rl-stratified.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/sparql-rl>: 86 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
