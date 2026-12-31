---
title: "DCAT 3"
nav_order: 4
permalink: /dcat3/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/dcat3"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# DCAT 3

DCAT is for catalogues: which datasets are there, what are they about, and where can you get them? If everyone describes data in the same way, one search can go through the catalogues of many organizations.

```turtle
ex:group-loans-2026 a dcat:Dataset ;
    dct:title "Loans per group, 2026"@en ;
    dcat:distribution ex:group-loans-as-csv .
```

A **dataset** is the data itself, and a **distribution** is one form in which you can get it, such as a file. Version 3 added versions and series of datasets.

The text has four conditions for a catalogue. In short: it is organized in datasets, distributions, services and series; it is there in RDF; everything it knows about them is in that RDF, with the words of DCAT where they exist; and those words are used with their own meaning. Few fields are required. If you need more, make a *DCAT profile* with your own rules. More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Catalogues of datasets and data services, with versions and series of datasets. The specification has four conditions for a catalogue. |
| **Token** | `dcat3` |
| **Address** | `https://ekgf.org/conformance-profiles/dcat3` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [Datasets and profiles](../terms.md#group-datasets-and-profiles) |
| **Registered family** | [Datasets and profiles](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [Data Catalog Vocabulary (DCAT) - Version 3](https://www.w3.org/TR/2024/REC-vocab-dcat-3-20240822/) (2024-08-22) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Replaces** | [DCAT 2](../vocabularies/dcat2.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
