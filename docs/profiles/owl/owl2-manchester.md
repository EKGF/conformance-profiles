---
title: "OWL 2 Manchester Syntax"
nav_order: 13
permalink: /owl2-manchester/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/owl2-manchester"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 Manchester Syntax

A way to write ontologies that is close to ordinary words:

```text
Class: MortgageLoan
    SubClassOf: Loan and (securedBy some Building)
```

It puts everything about one class together. Many people find it the easiest form to write and discuss.

It is a **Note** of W3C, not a standard, unlike the other documents of OWL 2. More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | A readable text form. |
| **Token** | `owl2-manchester` |
| **Address** | `https://ekgf.org/conformance-profiles/owl2-manchester` |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 syntaxes](../terms.md#group-owl-syntax) |
| **Registered family** | [OWL 2 syntaxes](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Note](../terms.md#note) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Manchester Syntax](https://www.w3.org/TR/2012/NOTE-owl2-manchester-syntax-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Format** | <http://www.w3.org/ns/formats/OWL_Manchester> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
