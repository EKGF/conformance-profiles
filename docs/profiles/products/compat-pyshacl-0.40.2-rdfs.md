---
title: "pySHACL 0.40.2, inference rdfs"
nav_order: 5
permalink: /compat-pyshacl-0.40.2-rdfs/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2-rdfs"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# pySHACL 0.40.2, inference rdfs

pySHACL is a Python library that checks RDF data with SHACL. It has a setting to derive facts before it checks. This profile is what version 0.40.2 does when that setting is [`rdfs`](../rdfs/rdfs.md).

With derived facts the report can be different, because more things belong to a class. So a comparison is only fair with the same setting. Without it, see [`compat-pyshacl-0.40.2`](compat-pyshacl-0.40.2.md). See also [Copies of products](../../families/products.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Inference option "rdfs". pySHACL uses its own class CustomRDFSSemantics here, not RDFS\_Semantics of owlrl. |
| **Token** | `compat-pyshacl-0.40.2-rdfs` |
| **Address** | `https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2-rdfs` |
| **Family** | [Copies of products](../../families/products.md) |
| **Group** | [Compatibility profiles](../../terms.md#group-compatibility) |
| **Status** | [behaviour of a product](../../terms.md#product-behaviour) |
| **Token is** | [stable](../../terms.md#stable) |
| **Product** | [pySHACL](../../terms.md#product-pyshacl) |
| **Product version** | 0.40.2 |
| **Variant** | `rdfs` |
| **Specification** | [pySHACL 0.40.2, source code](https://github.com/RDFLib/pySHACL/tree/v0.40.2) (version 0.40.2, 2026-10-28) |
| **Publisher** | [RDFLib project](../../terms.md#publisher-rdflib) |
| **Access** | [free](../../terms.md#free) |
| **Is close to** | [pySHACL 0.40.2](../products/compat-pyshacl-0.40.2.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
