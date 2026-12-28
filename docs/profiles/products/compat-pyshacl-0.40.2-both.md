---
title: "pySHACL 0.40.2, inference both"
nav_order: 7
permalink: /compat-pyshacl-0.40.2-both/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2-both"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# pySHACL 0.40.2, inference both

pySHACL is a Python library that checks RDF data with SHACL. It has a setting to derive facts before it checks. This profile is what version 0.40.2 does when that setting is `both`: RDFS and the rules of OWL 2 RL.

Other settings have profiles of their own: [`compat-pyshacl-0.40.2`](compat-pyshacl-0.40.2.md), [`compat-pyshacl-0.40.2-rdfs`](compat-pyshacl-0.40.2-rdfs.md) and [`compat-pyshacl-0.40.2-owlrl`](compat-pyshacl-0.40.2-owlrl.md). See also [Copies of products](../../families/products.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Inference option "both", also written "all" and "rdfsowlrl". pySHACL uses its own class CustomRDFSOWLRLSemantics here. |
| **Token** | `compat-pyshacl-0.40.2-both` |
| **Address** | `https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2-both` |
| **Family** | [Copies of products](../../families/products.md) |
| **Group** | [Compatibility profiles](../../terms.md#group-compatibility) |
| **Status** | [behaviour of a product](../../terms.md#product-behaviour) |
| **Token is** | [stable](../../terms.md#stable) |
| **Product** | [pySHACL](../../terms.md#product-pyshacl) |
| **Product version** | 0.40.2 |
| **Variant** | `both` |
| **Specification** | [pySHACL 0.40.2, source code](https://github.com/RDFLib/pySHACL/tree/v0.40.2) (version 0.40.2, 2026-10-28) |
| **Publisher** | [RDFLib project](../../terms.md#publisher-rdflib) |
| **Access** | [free](../../terms.md#free) |
| **Is close to** | [pySHACL 0.40.2](../products/compat-pyshacl-0.40.2.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
