---
title: "Datalog with named graphs"
nav_order: 11
permalink: /datalog-named-graphs/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-named-graphs"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datalog with named graphs

RDF can keep facts in separate, named collections: **named graphs**. A bank can have one for each of its systems. With this extra, a rule says in which graph it looks, and in which graph its result goes: *if the graph of the mortgage system says that a payment is late, put the loan in the graph with loans to watch.*

Often the name of the graph can also be unknown. Then the rule finds out which graph has the fact.

This is not a level but an extra that goes with any level. Datalog has no standard, and this extra has none either. So a claim or test must say what a rule without a graph reads: only the facts outside all named graphs, or everything together.

See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Rules that read or write facts in a named graph of RDF. An extra that goes with any level above. |
| **Token** | `datalog-named-graphs` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-named-graphs` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../terms.md#group-datalog) |
| **Status** | [no standard](../terms.md#no-standard) |
| **Token is** | [draft](../terms.md#draft) |
| **Also close to it** | [RDFox 7.7, Datalog](../products/compat-rdfox-7.7-datalog.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
