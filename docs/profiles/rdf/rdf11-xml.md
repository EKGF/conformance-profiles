---
title: "RDF 1.1 RDF/XML"
nav_order: 13
permalink: /rdf11-xml/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf11-xml"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF 1.1 RDF/XML

RDF/XML is the oldest format for RDF. It puts the facts in XML.

It's hard to read for people, and the same facts can be written in many ways. So don't handle it with ordinary XML tools that expect one fixed form. But it is still needed: many older files use it, and it is the format that every tool for [OWL 2](../../families/owl.md) has to know. More on the page [RDF and its formats](../../families/rdf.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | RDF/XML without triple terms. |
| **Token** | `rdf11-xml` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf11-xml` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF serialization formats](../terms.md#group-rdf-syntax) |
| **Registered family** | [RDF serialization formats](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [RDF 1.1 XML Syntax](https://www.w3.org/TR/2014/REC-rdf-syntax-grammar-20140225/) (version 1.1, 2014-02-25) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Is a profile of** | [RDF 1.2 RDF/XML](../rdf/rdf12-xml.md) |
| **Requires** | [RDF 1.1](../rdf/rdf11.md) |
| **Format** | <http://www.w3.org/ns/formats/RDF_XML> |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf11/rdf-xml>: 166 cases on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
