---
title: "Positive Datalog"
nav_order: 7
permalink: /datalog-positive/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-positive"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Positive Datalog

At this level a rule may use its own result. That is called **recursion**. With it you can follow a chain of any length:

```prolog
dependsOn(X, Y) :- supplies(Y, X).
dependsOn(X, Z) :- dependsOn(X, Y), dependsOn(Y, Z).
```

There is no "not". The answer is always the same, whatever the order of the rules, and the program always comes to an end. The next level is [`datalog-stratified`](datalog-stratified.md).

Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Recursion, no negation, no functions. |
| **Token** | `datalog-positive` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-positive` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../../terms.md#group-datalog) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |
| **Is a profile of** | [Datalog with stratified negation](../rules/datalog-stratified.md) |
| **Has the profiles** | [Datalog without recursion](../rules/datalog-nonrecursive.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
