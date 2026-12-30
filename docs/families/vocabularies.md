---
title: Shared vocabularies
parent: The families
nav_order: 8
permalink: /families/vocabularies/
description: "SKOS, Dublin Core, DCAT, DPROD, PROV, ODRL, PROF and EARL: ready-made words for RDF data, and what it means to conform to them."
---

# Shared vocabularies

RDF says how to write facts, but not which words to use. For your own subject you make those words yourself. For subjects that everyone has, such as *title*, *dataset* or *permission*, others have made them already.

## The problem

The bakery publishes its sales of each day. It writes `ex:maker`, the mill writes `ex:producedBy`, and the bank writes `ex:author`. All three mean the same, and no program knows it. If all three use `dct:creator`, a program for one works for the others too.

## Which one is for what?

![Vocabularies for RDF data, in four groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The others are standards.](../diagrams/vocabularies-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Vocabularies for RDF data, in four groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The others are standards.](../diagrams/vocabularies-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Vocabularies for RDF data, in four groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The others are standards.](../diagrams/vocabularies-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Vocabularies for RDF data, in four groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The others are standards.](../diagrams/vocabularies-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

You don't choose one of them. They are made to be used together.

## An example

The bakery offers its sales as a **data product**: data with an owner and a purpose, made for others to use.

```turtle
ex:sales a dprod:DataProduct ;                      # DPROD
    rdfs:label "Daily sales" ;
    dprod:purpose "Plan how much flour to order." ;
    dprod:dataProductOwner ex:ada ;
    dprod:outputDataset ex:sales-2026 .

ex:sales-2026 a dcat:Dataset ;                      # DCAT
    dct:title "Sales of 2026"@en ;                  # DCMI Metadata Terms
    dcat:theme ex:bread ;
    prov:wasDerivedFrom ex:cash-register ;          # PROV
    odrl:hasPolicy ex:for-the-mill .                # ODRL

ex:ada a prov:Agent .

ex:bread a skos:Concept ;                           # SKOS
    skos:prefLabel "bread"@en , "brood"@nl .

ex:for-the-mill a odrl:Set ;
    odrl:permission [
        odrl:target ex:sales-2026 ;
        odrl:action odrl:use ] .
```

A program that has never heard of this bakery can now find the dataset, show it in two languages, say where it came from, and tell the mill that it may use it.

## What does it mean to conform?

"Supports SKOS" says even less than "supports SPARQL". A vocabulary is only a set of words, so ask two things. *Who* conforms: the data, or a product that makes, reads or checks such data? And what does the text demand?

| Profile | What its text says about conforming | Can a program check it? |
| --- | --- | --- |
| [`skos`](../profiles/vocabularies/skos.md) | It has no formal idea of conformance. But it says when data contradicts SKOS. For example, a term has at most one preferred name in each language | Yes, for contradictions |
| [`dcmi-terms-2020`](../profiles/vocabularies/dcmi-terms-2020.md) | Nothing. It only says what each word means | Hardly |
| [`dcat3`](../profiles/vocabularies/dcat3.md), [`dcat2`](../profiles/vocabularies/dcat2.md) | Four conditions for a catalogue. One is that it uses the words as they are defined | Partly |
| [`dprod10`](../profiles/vocabularies/dprod10.md) | A data product conforms if it satisfies the SHACL shapes of the specification. They check the kind of each value, and don't make any field required | **Yes, completely** |
| [`prov-o`](../profiles/vocabularies/prov-o.md) | Which parts of the text count, but no list of conditions for data | Partly |
| [`prov-constraints`](../profiles/vocabularies/prov-constraints.md) | Exactly when a description of an origin is valid, and what a program that checks it must do | **Yes, with 238 official tests** |
| [`odrl22`](../profiles/vocabularies/odrl22.md), [`odrl22-core`](../profiles/vocabularies/odrl22-core.md) | Rules for a policy, and for programs that read one | Partly |
| [`prof`](../profiles/vocabularies/prof.md) | Which parts of the text count. It announces SHACL shapes as tests, but the text has an open issue about them | Partly |
| [`earl10`](../profiles/vocabularies/earl10.md) | A list of conditions for a report, in the [Developer Guide](https://www.w3.org/TR/2017/NOTE-EARL10-Guide-20170202/). For example, each result has exactly one test and one thing that was tested | Yes, for these conditions |

> [!TIP]
> Data that only uses the right words can still be nonsense. A good claim names the profile, says what was checked and how: *"Our catalogue conforms to* [`dcat3`](../profiles/vocabularies/dcat3.md)*. We checked it with these SHACL shapes, on this day."*

## Your own rules on top

DCAT has almost no fields that you *must* fill in, because it has to work for everyone. So groups of organizations add their own rules: *in our catalogues every dataset has a contact*. DCAT calls that a **DCAT profile**, and its rules say that a catalogue that follows the profile also conforms to DCAT. [DCAT-AP](https://semiceu.github.io/DCAT-AP/releases/3.0.0/), for open data in Europe, is a well-known one. ODRL has profiles too.

**PROF** is the vocabulary to describe such profiles. The [list of this site](../profiles/README.md) is written with it. **EARL** is for the results: with both, you can say in data *which* profile was tested, and *what* came out. [What a test suite says](../guide/what-tests-say.md) shows its five outcomes.

## The official texts

- [SKOS Reference](https://www.w3.org/TR/2009/REC-skos-reference-20090818/), 18 August 2009, a standard of W3C
- [DCMI Metadata Terms](https://www.dublincore.org/specifications/dublin-core/dcmi-terms/2020-01-20/), 20 January 2020
- [DCAT 3](https://www.w3.org/TR/2024/REC-vocab-dcat-3-20240822/), 22 August 2024, and [DCAT 2](https://www.w3.org/TR/2020/REC-vocab-dcat-2-20200204/), 4 February 2020
- [DPROD 1.0 beta 2](https://www.omg.org/spec/DPROD/1.0/Beta2/), September 2026, and [a guide](https://ekgf.org/dprod/). It is adopted by OMG but not final. EKGF, which also makes this site, works on it
- [PROV-O](https://www.w3.org/TR/2013/REC-prov-o-20130430/) and [PROV-CONSTRAINTS](https://www.w3.org/TR/2013/REC-prov-constraints-20130430/), 30 April 2013
- [ODRL Information Model](https://www.w3.org/TR/2018/REC-odrl-model-20180215/) and [Vocabulary](https://www.w3.org/TR/2018/REC-odrl-vocab-20180215/), 15 February 2018
- [PROF](https://www.w3.org/TR/2019/NOTE-dx-prof-20191218/), 18 December 2019, and [EARL](https://www.w3.org/TR/2017/NOTE-EARL10-Schema-20170202/), 2 February 2017. Both are Notes, not standards

Next: [property graphs](property-graphs.md).
