---
title: "Datalog without recursion"
nav_order: 6
permalink: /datalog-nonrecursive/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-nonrecursive"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datalog without recursion

The simplest level of Datalog: rules of the type *if this and this, then that*, where no rule uses its own result, not even through other rules.

```prolog
colleague(X, Y) :- worksFor(X, S), worksFor(Y, S).
```

Every query of this sort can also be written in ordinary SQL. Use this level for a product that can't handle recursion. The next level is [`datalog-positive`](datalog-positive.md).

Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Positive rules without a cycle. |
| **Token** | `datalog-nonrecursive` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-nonrecursive` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../../terms.md#group-datalog) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |
| **Is a profile of** | [Positive Datalog](../rules/datalog-positive.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
