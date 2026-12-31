---
title: "PROF"
nav_order: 5
permalink: /prof/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/prof"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# PROF

PROF is a vocabulary for exactly what this site has: profiles. It says which standard a profile is based on, and which files belong to it, such as the text, a schema or tests.

```turtle
ex:our-catalogue-rules a prof:Profile ;
    prof:isProfileOf ex:dcat ;
    prof:hasToken "our-catalogue-rules"^^xsd:token .
```

The [data behind this list](https://ekgf.org/conformance-profiles/list/) is written with it. One rule is useful to remember: data that conforms to a profile must also conform to everything that it is a profile of.

PROF is a Note of W3C of 18 December 2019, and not a standard. The text announces SHACL shapes to test descriptions, but has an open issue about them.

More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Profiles of standards, how they relate, and which files belong to them. This list is written with it. |
| **Token** | `prof` |
| **Address** | `https://ekgf.org/conformance-profiles/prof` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [Datasets and profiles](../terms.md#group-datasets-and-profiles) |
| **Registered family** | [Datasets and profiles](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Note](../terms.md#note) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [The Profiles Vocabulary](https://www.w3.org/TR/2019/NOTE-dx-prof-20191218/) (2019-12-18) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
