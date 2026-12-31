---
title: OWL 2
parent: The families
nav_order: 3
permalink: /families/owl/
description: "OWL 2: precise definitions of words, in several sizes, with two ways to say what follows."
---

# OWL 2

**OWL** (Web Ontology Language) is a language for precise definitions. A set of such definitions is called an **ontology**. A program that works out what follows from it is a **reasoner**.

## The problem

RDFS can say that every mortgage loan is a loan. It can't say that nothing is both a company and a building, that a loan has exactly one currency, or that "owns" and "is owned by" are the same relation seen from two sides. Without such statements a program can't find contradictions, and misses facts that people think are obvious.

## An example

```turtle
ex:owns    owl:inverseOf    ex:ownedBy .    # the same relation, two directions
ex:Company owl:disjointWith ex:Building .   # nothing is both

ex:harbour  a ex:Company ; ex:owns ex:quayside .
ex:quayside a ex:Company .
```

A reasoner concludes that `ex:quayside ex:ownedBy ex:harbour`. If somebody mixes up the company with its building, and adds `ex:quayside a ex:Building`, it reports that the data contradicts itself.

> [!NOTE]
> OWL does not assume that your data is complete. If the data has no currency for a loan, OWL does not call that an error. It only means that the currency is not known. This is called the **open world**.

## The sizes

More expressive definitions cost more computing. So OWL 2 has several sizes. W3C calls the three smaller ones *profiles*, and that is where the word on this site comes from.

![The sizes EL for very large vocabularies, QL for questions over much data and RL for rules on facts are each a part of DL. DL has limits, so that a reasoner can always finish. It is a part of Full, which has no limits.](../diagrams/owl-sizes-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![The sizes EL for very large vocabularies, QL for questions over much data and RL for rules on facts are each a part of DL. DL has limits, so that a reasoner can always finish. It is a part of Full, which has no limits.](../diagrams/owl-sizes-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![The sizes EL for very large vocabularies, QL for questions over much data and RL for rules on facts are each a part of DL. DL has limits, so that a reasoner can always finish. It is a part of Full, which has no limits.](../diagrams/owl-sizes-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![The sizes EL for very large vocabularies, QL for questions over much data and RL for rules on facts are each a part of DL. DL has limits, so that a reasoner can always finish. It is a part of Full, which has no limits.](../diagrams/owl-sizes-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

The arrow means "is a part of". The three smaller ones overlap, but none is a part of another.

| Size and profile | Made for | What it gives up |
| --- | --- | --- |
| [`owl2-el`](../profiles/owl/owl2-el.md) | Vocabularies with very many classes, as in medicine | For example "not", "or", and relations in two directions |
| [`owl2-ql`](../profiles/owl/owl2-ql.md) | Few definitions and a great many facts in an SQL database. A question about the ontology can be rewritten as a question to that database | For example chains of relations, and "is the same as" |
| [`owl2-rl`](../profiles/owl/owl2-rl.md) | Programs that work with rules on RDF triples | For example "there is some lender, but I don't know which" as a conclusion |
| [`owl2-dl`](../profiles/owl/owl2-dl.md) | The largest size with a guarantee: a reasoner can always reach an answer, in theory | Some free combinations of words |
| [`owl2-full`](../profiles/owl/owl2-full.md) | Any RDF graph | The guarantee |

## Two ways to say what follows

OWL 2 has two definitions of meaning.

- [`owl2-direct-semantics`](../profiles/owl/owl2-direct-semantics.md) starts from the ontology as a set of statements. It goes with OWL 2 DL and the smaller sizes.
- [`owl2-rdf-based-semantics`](../profiles/owl/owl2-rdf-based-semantics.md) starts from the triples. It works for any RDF graph and extends the meaning of RDFS.

They agree on most things that people use, but not on everything. So a full claim has two parts: a size and a meaning. For example: *[`owl2-el`](../profiles/owl/owl2-el.md) with [`owl2-direct-semantics`](../profiles/owl/owl2-direct-semantics.md).*

There is a third way, which many products use: the ready-made rules in the specification of OWL 2 RL, here [`owl2-rl-rdf-rules`](../profiles/owl/owl2-rl-rdf-rules.md). They work on any RDF graph. What they find is right. For ontologies of size RL they find all facts of certain simple forms. For other data they can miss some.

## Files

An ontology can be written in several ways. A tool for OWL 2 has to be able to exchange **RDF/XML**. The other forms are a choice.

| Form | For whom | Profile |
| --- | --- | --- |
| RDF/XML, Turtle and other RDF formats | Exchange, and tools for RDF | See [RDF](rdf.md), and [`owl2-rdf-mapping`](../profiles/owl/owl2-rdf-mapping.md) for the translation |
| Functional-Style Syntax | People who read the specification | [`owl2-functional`](../profiles/owl/owl2-functional.md) |
| Manchester Syntax | People who write definitions | [`owl2-manchester`](../profiles/owl/owl2-manchester.md) |
| OWL/XML | Programs that work with XML | [`owl2-xml`](../profiles/owl/owl2-xml.md) |

The first example in Manchester Syntax:

```text
ObjectProperty: owns
    InverseOf: ownedBy

Class: Company
    DisjointWith: Building
```

## The versions

| Version | Status and date | What changed |
| --- | --- | --- |
| OWL 1 | Standard, 10 February 2004 | Three sizes: Lite, DL and Full |
| OWL 2 | Standard, 27 October 2009 | Chains of relations, keys, more about datatypes and counting, and the sizes EL, QL and RL |
| OWL 2, second edition | **The standard**, 11 December 2012 | Corrections. No new features |

Every ontology of OWL 1 is still valid. We found no draft of a newer version.

## Also in this family

- [`pd-star`](../profiles/owl/pd-star.md): a set of rules from a journal article of 2005. It was one of the inspirations for OWL 2 RL.
- [`owl2-rl-rdf-rules-rdfs`](../profiles/owl/owl2-rl-rdf-rules-rdfs.md): the rules of OWL 2 RL together with all of RDFS.
- [`datatypes-owl2-rl`](../profiles/rdfs/datatypes-owl2-rl.md): the datatypes that go with OWL 2 RL.

## The official tests

W3C keeps an [archive with 355 approved tests](https://www.w3.org/2009/11/owl-test/). Each says for which sizes and for which of the two meanings it counts: 266 for DL, 67 for EL, 45 for QL and 70 for RL. A test can count for several.

The specification itself warns that these tests are not complete. Passing all of them does not prove that a program conforms. Failing one does prove that it doesn't, provided that the test itself is right.

## The official texts

- [Overview](https://www.w3.org/TR/2012/REC-owl2-overview-20121211/): start here
- [Primer](https://www.w3.org/TR/2012/REC-owl2-primer-20121211/): an introduction with examples in all forms
- [Profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/): EL, QL and RL
- [Conformance](https://www.w3.org/TR/2012/REC-owl2-conformance-20121211/): what a tool must do, and the tests
- [Direct Semantics](https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/) and [RDF-Based Semantics](https://www.w3.org/TR/2012/REC-owl2-rdf-based-semantics-20121211/)

Next: [rules](rules.md), or [how to check data](shacl.md).
