---
title: "JSON-LD 1.1"
nav_order: 15
permalink: /json-ld11/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/json-ld11"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# JSON-LD 1.1

JSON is the format that most programs on the Web use. JSON-LD adds a small part, the **context**, that says what the words in it mean. Then the same file is ordinary JSON for one program and RDF for another.

```json
{
  "@context": { "@vocab": "http://example.org/" },
  "@id": "http://example.org/quayside",
  "name": "Quayside House Ltd"
}
```

A context can also be on another website. Then a program has to fetch it, and the meaning of your file depends on that site.

This profile is about the format. For the operations on it, see [`json-ld11-api`](json-ld11-api.md). More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The syntax. RDF in and out uses toRdf and fromRdf of the API. |
| **Token** | `json-ld11` |
| **Address** | `https://ekgf.org/conformance-profiles/json-ld11` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [JSON-LD 1.1](https://www.w3.org/TR/2020/REC-json-ld11-20200716/) (version 1.1, 2020-07-16) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Requires** | [RDF 1.1](../rdf/rdf11.md) |
| **Is required by** | [JSON-LD 1.1 API](../rdf/json-ld11-api.md) |
| **Format** | <http://www.w3.org/ns/formats/JSON-LD> |
| **Tests** | <https://github.com/w3c/json-ld-api/tree/main/tests>: 522 cases on 28 December 2026: toRdf 468, fromRdf 54 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
