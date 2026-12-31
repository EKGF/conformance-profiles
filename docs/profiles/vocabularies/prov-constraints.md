---
title: "PROV-CONSTRAINTS"
nav_order: 8
permalink: /prov-constraints/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/prov-constraints"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# PROV-CONSTRAINTS

A description of an origin can be impossible: a report that was used before it was made. This standard says exactly when such a description is **valid**. It has rules about order in time, about what must be unique, and about what can't be the same thing.

It is written for programs that check. Such a program may work in any way, as long as its answer is the same as with the steps in the text.

There are official test cases. Each is a small description that is valid or not. For RDF we counted 238 on 30 December 2026: 176 are valid and 62 are not. The same cases exist in two other notations of PROV, so you don't need [`prov-o`](prov-o.md) for this profile. Say in a claim which notation was tested.

More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Which descriptions of an origin are valid. For example, nothing is used before it exists. |
| **Token** | `prov-constraints` |
| **Address** | `https://ekgf.org/conformance-profiles/prov-constraints` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [Provenance](../terms.md#group-provenance) |
| **Registered family** | [Provenance](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [Constraints of the PROV Data Model](https://www.w3.org/TR/2013/REC-prov-constraints-20130430/) (2013-04-30) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Tests** | <https://dvcs.w3.org/hg/prov/raw-file/default/testcases/process.html>: 238 cases on 30 December 2026: valid 176, not valid 62 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
