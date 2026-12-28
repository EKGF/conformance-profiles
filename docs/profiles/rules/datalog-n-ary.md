---
title: "Datalog with predicates of any arity"
nav_order: 12
permalink: /datalog-n-ary/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-n-ary"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Datalog with predicates of any arity

A fact in RDF has a subject, a property and a value. In Datalog a fact can have any number of places. *Lorry 7 goes from the mill to the bakery on Monday* is one fact with four:

```prolog
trip(lorry7, mill, bakery, monday).
```

The number of places is the **arity**, and "n-ary" means that it can be any number. A product for RDF alone needs an extra node for such a fact, with a property for each place.

This is not a level but an extra that goes with any level. Some products only read such facts in the condition of a rule, and can't conclude them. So a claim must say which of the two it means.

See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Facts with any number of terms, and not only the two or three that RDF needs. An extra that goes with any level above. |
| **Token** | `datalog-n-ary` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-n-ary` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../../terms.md#group-datalog) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |
| **Also close to it** | [RDFox 7.7, Datalog](../products/compat-rdfox-7.7-datalog.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
