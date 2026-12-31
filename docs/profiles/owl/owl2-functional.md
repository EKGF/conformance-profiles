---
title: "OWL 2 Functional-Style Syntax"
nav_order: 11
permalink: /owl2-functional/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/owl2-functional"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# OWL 2 Functional-Style Syntax

A way to write ontologies that follows the structure of the specification exactly: one statement, one line.

```text
SubClassOf( :MortgageLoan :Loan )
```

You'll meet it in the documents of OWL 2 and in tests. For exchange between tools the standard asks for RDF/XML, [`rdf11-xml`](../rdf/rdf11-xml.md). For people [`owl2-manchester`](owl2-manchester.md) is easier to read. More on the page [OWL 2](../../families/owl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The text form of the structural specification. |
| **Token** | `owl2-functional` |
| **Address** | `https://ekgf.org/conformance-profiles/owl2-functional` |
| **Family** | [OWL 2](../../families/owl.md) |
| **Group** | [OWL 2 syntaxes](../terms.md#group-owl-syntax) |
| **Registered family** | [OWL 2 syntaxes](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [stable](../terms.md#stable) |
| **Specification** | [OWL 2 Web Ontology Language Structural Specification and Functional-Style Syntax](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/) (version 2 (second edition), 2012-12-11) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Format** | <http://www.w3.org/ns/formats/OWL_Functional> |
| **Tests** | <https://www.w3.org/2009/11/owl-test/approved/all.rdf>: some approved cases are written in it |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
