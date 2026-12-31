---
title: "RDF 1.1 TriG"
nav_order: 7
permalink: /rdf11-trig/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11-trig"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1 TriG

TriG is Turtle for several graphs in one file. Each graph has a name and stands between braces:

```trig
@prefix ex: <http://example.org/> .
ex:companyRegister { ex:harbour ex:owns ex:quayside . }
```

Use it to keep facts from different sources apart. The version with one line per fact is [`rdf11-n-quads`](rdf11-n-quads.md). More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | TriG without triple terms. |
| **Token** | `rdf11-trig` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11-trig` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 TriG](https://www.w3.org/TR/2014/REC-trig-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.2 TriG](../rdf/rdf12-trig.md) |
| **Requires** | [RDF 1.1](../rdf/rdf11.md) |
| **Format** | <http://www.w3.org/ns/formats/TriG> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-trig>: 357 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
