---
title: "pySHACL 0.40.2"
nav_order: 4
permalink: /compat-pyshacl-0.40.2/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# pySHACL 0.40.2

pySHACL is a Python library that checks RDF data with SHACL. This profile is what version 0.40.2 does with its normal settings: it doesn't derive facts first, and the extras of [`shacl10-af`](../shacl/shacl10-af.md) and [`shacl10-js`](../shacl/shacl10-js.md) are off. A test that needs them has to say so.

Use it if you replace this library and want the same reports as before. If you want to follow the standard, test against [`shacl10-core`](../shacl/shacl10-core.md) and [`shacl10-sparql`](../shacl/shacl10-sparql.md). See [Copies of products](../../families/products.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Validation without inference, the default. Advanced features and JavaScript are off by default; a test that needs them has to say so. |
| **Token** | `compat-pyshacl-0.40.2` |
| **Address** | `https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2` |
| **Family** | [Copies of products](../../families/products.md) |
| **Group** | [Compatibility profiles](../../terms.md#group-compatibility) |
| **Status** | [behaviour of a product](../../terms.md#product-behaviour) |
| **Token is** | [stable](../../terms.md#stable) |
| **Product** | [pySHACL](../../terms.md#product-pyshacl) |
| **Product version** | 0.40.2 |
| **Specification** | [pySHACL 0.40.2, source code](https://github.com/RDFLib/pySHACL/tree/v0.40.2) (version 0.40.2, 2026-10-28) |
| **Publisher** | [RDFLib project](../../terms.md#publisher-rdflib) |
| **Access** | [free](../../terms.md#free) |
| **Is close to** | [SHACL Advanced Features](../shacl/shacl10-af.md), [SHACL 1.0 Core](../shacl/shacl10-core.md), [SHACL JavaScript Extensions](../shacl/shacl10-js.md), [SHACL 1.0 SPARQL](../shacl/shacl10-sparql.md) |
| **Also close to it** | [pySHACL 0.40.2, inference rdfs](../products/compat-pyshacl-0.40.2-rdfs.md), [pySHACL 0.40.2, inference owlrl](../products/compat-pyshacl-0.40.2-owlrl.md), [pySHACL 0.40.2, inference both](../products/compat-pyshacl-0.40.2-both.md) |
| **Tests** | <https://github.com/RDFLib/pySHACL/tree/v0.40.2/test> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
