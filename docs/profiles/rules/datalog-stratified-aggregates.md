---
title: "Datalog with stratified aggregates"
nav_order: 9
permalink: /datalog-stratified-aggregates/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-stratified-aggregates"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datalog with stratified aggregates

This level adds counting, sums, the smallest, the largest and the average. As with "not", the program first finishes the list, and then counts. So a count can't depend on itself.

Products differ here in details: do two equal values count twice? What is the sum of nothing? A test has to say what it expects.

The level below is [`datalog-stratified`](datalog-stratified.md). Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Also count, sum, min, max, avg, without a cycle through an aggregate. |
| **Token** | `datalog-stratified-aggregates` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-stratified-aggregates` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../../terms.md#group-datalog) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |
| **Has the profiles** | [Datalog with stratified negation](../rules/datalog-stratified.md) |
| **Also close to it** | [RDFox 7.7, Datalog](../products/compat-rdfox-7.7-datalog.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
