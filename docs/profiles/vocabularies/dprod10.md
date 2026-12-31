---
title: "DPROD 1.0"
nav_order: 6
permalink: /dprod10/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/dprod10"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# DPROD 1.0

A **data product** is data that somebody offers to others, with an owner, a purpose and a promise to look after it. DPROD has the words to describe one. It builds on [`dcat3`](dcat3.md): the data that goes in and out of a data product is described with DCAT.

```turtle
ex:group-loans a dprod:DataProduct ;
    dprod:dataProductOwner ex:ada ;
    dprod:purpose "See how much we lent to each group of companies." ;
    dprod:outputDataset ex:group-loans-2026 .
```

Its condition is short and clear: a data product conforms if it satisfies the [SHACL](../../families/shacl.md) shapes in the file [dprod-shapes.ttl](https://www.omg.org/spec/DPROD/20260601/dprod-shapes.ttl). So any program for SHACL can check it. The shapes look at the kind of each value, for example that the owner is a person or an organization. They don't make any field required, so a data product without an owner also conforms. If you want to demand one, add a shape of your own.

This is version 1.0 **beta 2**, which OMG lists as of September 2026. It is adopted but not final. EKGF, which makes this list, also works on DPROD. There is [a guide with examples](https://ekgf.org/dprod/).

More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Data products: their owner, purpose, status, and the data that goes in and out. A data product conforms if it satisfies the SHACL shapes of the specification. |
| **Token** | `dprod10` |
| **Address** | `https://ekgf.org/conformance-profiles/dprod10` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [OMG Data Product Ontology (DPROD)](../terms.md#group-dprod) |
| **Registered family** | [OMG Data Product Ontology (DPROD)](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Beta specification](../terms.md#beta-specification) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [Data Product Ontology (DPROD)](https://www.omg.org/spec/DPROD/1.0/Beta2/) (version 1.0 beta 2, 2026-09) |
| **Publisher** | [OMG](../terms.md#publisher-omg) |
| **Access** | [free](../terms.md#free) |
| **Tests** | <https://www.omg.org/spec/DPROD/20260601/dprod-shapes.ttl>: the SHACL shapes that define conformance, not a list of test cases |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
