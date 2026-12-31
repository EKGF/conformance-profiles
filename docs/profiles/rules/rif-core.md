---
title: "RIF Core"
nav_order: 1
permalink: /rif-core/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rif-core"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RIF Core

RIF is a format to exchange rules between programs of different makers. Core is the part that its larger dialects share. It has simple rules of the type *if this and this, then that*, facts, and many functions for numbers, texts and dates. It has no "not" and no counting.

It is a finished standard of W3C. Programs exchange it as XML. Conclusions can go on without an end if rules calculate new numbers, so most tests ask if *one* fact follows. More on the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Datalog with frames, IRIs, XML Schema datatypes and the built-in functions of RIF DTB. |
| **Token** | `rif-core` |
| **Address** | `https://ekgf.org/conformance-profiles/rif-core` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [W3C rule languages](../terms.md#group-rules) |
| **Registered family** | [W3C rule languages](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RIF Core Dialect](https://www.w3.org/TR/2013/REC-rif-core-20130205/) (version second edition, 2013-02-05) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is required by** | [RIF Core entailment in SPARQL](../rules/rif-core-entailment.md) |
| **Format** | <http://www.w3.org/ns/formats/RIF_XML> |
| **Tests** | <https://www.w3.org/2005/rules/test/repository/CoreTests.xml>: 46 approved cases |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
