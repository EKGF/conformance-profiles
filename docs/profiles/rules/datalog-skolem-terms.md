---
title: "Datalog with Skolem terms"
nav_order: 13
permalink: /datalog-skolem-terms/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-skolem-terms"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datalog with Skolem terms

Plain Datalog only combines names that are there already. Sometimes a rule needs a new thing: *each customer with an order gets one file*. The file has no name yet, so the rule makes one from the customer.

The important part is that the same customer always gives the same file, however often the rule runs and whichever rule asks. A **Skolem term** is such a name that is made from other terms, after the logician Thoralf Skolem. In RDF, the new thing is often a blank node.

This is not a level but an extra that goes with any level. Take care: with recursion, new things can lead to more new things without an end.

The draft of [`sparql12-rl`](sparql12-rl.md) can make new blank nodes too. There, each solution of a rule gives another one, and two rules never share one.

See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Rules that make a new thing from known things. The same known things always give the same new thing. An extra that goes with any level above. |
| **Token** | `datalog-skolem-terms` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-skolem-terms` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../../terms.md#group-datalog) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |
| **Also close to it** | [RDFox 7.7, Datalog](../products/compat-rdfox-7.7-datalog.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
