---
title: "SKOS"
nav_order: 1
permalink: /skos/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/skos"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SKOS

SKOS is for lists of terms: a thesaurus, a classification, the menu of a website. A term is a **concept**. It can have names in many languages, a broader and a narrower concept, and a definition.

```turtle
ex:commercial-mortgage-loan a skos:Concept ;
    skos:prefLabel "commercial mortgage loan"@en ;
    skos:broader ex:mortgage-loan .
```

The text says openly that it "does not define a formal notion of conformance". But it does say when data contradicts SKOS. For example:

- A concept has at most one preferred name in each language.
- Something can't be both a concept and a list of concepts.
- Two concepts can't be both *related* and *broader*, also not through other concepts.

So a claim for this profile means: *the data has no such contradiction*. SKOS does not say that a broader concept is a class. "Commercial mortgage loan" is narrower than "mortgage loan", and nothing else follows from it.

More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Lists of terms, such as a thesaurus or a classification. Data must not contradict the data model of SKOS, with its integrity conditions. |
| **Token** | `skos` |
| **Address** | `https://ekgf.org/conformance-profiles/skos` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [SKOS](../terms.md#group-skos) |
| **Registered family** | [SKOS](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [SKOS Simple Knowledge Organization System Reference](https://www.w3.org/TR/2009/REC-skos-reference-20090818/) (2009-08-18) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
