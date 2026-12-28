---
title: "Datalog with equality"
nav_order: 14
permalink: /datalog-equality/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-equality"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datalog with equality

Two lists of customers have different names for one bakery. The property `owl:sameAs` says that both names are for the same thing. With this extra, a program acts on that: what is true of one name is true of the other, in every place of a fact.

Without it, `owl:sameAs` is a property like any other, and nothing is copied. Many products have a setting for it, and some have it off at first. So a claim or test must say that it is on.

The meaning is the part of [`owl2-rl`](../owl/owl2-rl.md) about `owl:sameAs`: it goes in both directions, it can be chained, and facts are copied. The rest of OWL is not in this profile.

This is not a level. A program may refuse "not" or counting together with equality.

See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | owl:sameAs means that two names are for one thing, so each fact about one is also a fact about the other. An extra that a product turns on. |
| **Token** | `datalog-equality` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-equality` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../../terms.md#group-datalog) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
