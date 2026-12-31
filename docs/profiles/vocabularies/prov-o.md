---
title: "PROV-O"
nav_order: 7
permalink: /prov-o/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/prov-o"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# PROV-O

PROV-O says where something came from. It has three basic ideas: a **thing** (an *entity*), an **activity** that made or used it, and an **agent** who was responsible.

```turtle
ex:group-loans-2026 a prov:Entity ;
    prov:wasGeneratedBy ex:monthly-run ;
    prov:wasAttributedTo ex:ada .
```

It is the PROV model written for RDF and OWL. The text says which of its parts count, but has no list of conditions for data. Whether a description of an origin makes sense is the subject of another profile: [`prov-constraints`](prov-constraints.md).

More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Where something came from: who made it, when, with what, and from what. |
| **Token** | `prov-o` |
| **Address** | `https://ekgf.org/conformance-profiles/prov-o` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [Provenance](../terms.md#group-provenance) |
| **Registered family** | [Provenance](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [PROV-O: The PROV Ontology](https://www.w3.org/TR/2013/REC-prov-o-20130430/) (2013-04-30) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
