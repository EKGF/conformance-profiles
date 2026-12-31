---
title: "Datalog with stratified negation"
nav_order: 8
permalink: /datalog-stratified/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-stratified"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datalog with stratified negation

This level adds "not". The rule below says that a company is outside the group if Harbour Holding doesn't control it:

```prolog
outside(X) :- company(X), not controls(harbourHolding, X).
```

The program has to know *everything* about control before it can say "not". So it works in layers (**strata**): first who controls whom, then who is outside the group. If the rules can't be put in layers, such as *A if not A*, the program should refuse them.

The next level is [`datalog-stratified-aggregates`](datalog-stratified-aggregates.md). Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Positive Datalog plus "not", without a cycle through "not". |
| **Token** | `datalog-stratified` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-stratified` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../terms.md#group-datalog) |
| **Status** | [no standard](../terms.md#no-standard) |
| **Token is** | [draft](../terms.md#draft) |
| **Is a profile of** | [Datalog with stratified aggregates](../rules/datalog-stratified-aggregates.md) |
| **Has the profiles** | [Positive Datalog](../rules/datalog-positive.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
