---
title: "RDFox 7.7, Datalog"
nav_order: 9
permalink: /compat-rdfox-7.7-datalog/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/compat-rdfox-7.7-datalog"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDFox 7.7, Datalog

RDFox is a database for RDF that works with rules. This profile is only about its language for rules, as the public documentation of version 7.7 describes it. It is written from that documentation. It has not been compared with the product itself.

The level in this list that is close to it is [`datalog-stratified-aggregates`](../rules/datalog-stratified-aggregates.md), with the extras [`datalog-built-ins`](../rules/datalog-built-ins.md), [`datalog-named-graphs`](../rules/datalog-named-graphs.md), [`datalog-n-ary`](../rules/datalog-n-ary.md) and [`datalog-skolem-terms`](../rules/datalog-skolem-terms.md). Equality is a setting that is off at first, so it is not in this profile. The draft of a standard for rules on RDF is [`sparql12-rl`](../rules/sparql12-rl.md). See [Copies of products](../../families/products.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The rule language as the documentation of RDFox describes it: triples in the default graph and in named graphs, NOT, AGGREGATE, BIND, FILTER and SKOLEM, with the stratification of RDFox. |
| **Token** | `compat-rdfox-7.7-datalog` |
| **Address** | `https://ekgf.org/conformance-profiles/compat-rdfox-7.7-datalog` |
| **Family** | [Copies of products](../../families/products.md) |
| **Group** | [Compatibility profiles](../../terms.md#group-compatibility) |
| **Status** | [behaviour of a product](../../terms.md#product-behaviour) |
| **Token is** | [draft](../../terms.md#draft) |
| **Product** | [RDFox](../../terms.md#product-rdfox) |
| **Product version** | 7.7 |
| **Variant** | `datalog` |
| **Specification** | [RDFox documentation: Reasoning](https://docs.oxfordsemantic.tech/7.7/reasoning.html) (version 7.7) |
| **Publisher** | [Oxford Semantic Technologies](../../terms.md#publisher-oxford-semantic) |
| **Access** | [free](../../terms.md#free) |
| **Is close to** | [Datalog built-ins](../rules/datalog-built-ins.md), [Datalog with predicates of any arity](../rules/datalog-n-ary.md), [Datalog with named graphs](../rules/datalog-named-graphs.md), [Datalog with Skolem terms](../rules/datalog-skolem-terms.md), [Datalog with stratified aggregates](../rules/datalog-stratified-aggregates.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
