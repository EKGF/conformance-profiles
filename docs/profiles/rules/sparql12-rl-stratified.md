---
title: "SPARQL 1.2 RL, stratified"
nav_order: 5
permalink: /sparql12-rl-stratified/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/sparql12-rl-stratified"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SPARQL 1.2 RL, stratified

The **draft** of SPARQL 1.2 RL has two conditions for a set of rules. This is the second. It looks at all rules together: they must fit in layers, so that each layer is finished before the next one reads it.

*Who has no debts gets credit. Who gets credit has debts.* These two rules go round in a circle through the word "no". There is no order in which they can be finished, so they have no layers, and the draft doesn't say what their results are. The same holds for a circle through a rule that counts or sums, that calculates a value, or that makes something new: a blank node, or a triple term with a variable. Such a rule runs only once. A circle without any of these is allowed.

In this list, rules with this profile are also [`sparql12-rl-well-formed`](sparql12-rl-well-formed.md). That relation is our choice: the draft defines results only for rules with both conditions, but it doesn't call one a part of the other. More on the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Well-formed rules that fit in layers: no rule depends on its own result through a negation, an aggregate, a calculation or a new term (section 4.4). |
| **Token** | `sparql12-rl-stratified` |
| **Address** | `https://ekgf.org/conformance-profiles/sparql12-rl-stratified` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [W3C rule languages](../terms.md#group-rules) |
| **Registered family** | [W3C rule languages](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Working Draft](../terms.md#working-draft) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SPARQL 1.2 RL](https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/) (version 1.2, 2026-12-22) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [SPARQL 1.2 RL, well-formed](../rules/sparql12-rl-well-formed.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl12-test-suite/tests/sparql-rl>: 21 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
