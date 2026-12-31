---
title: RDFS and what follows
parent: The families
nav_order: 2
permalink: /families/rdfs/
description: "RDF Schema and entailment: simple vocabularies, and which facts follow from others."
---

# RDFS and what follows

**RDFS** (RDF Schema) is a small language for describing the words that you use in RDF: which kinds of things there are, and how they relate.

## The problem

Your data says that M-20417 is a mortgage loan. Someone asks for all *loans*. For a banker it's clear that M-20417 belongs in the answer. A program only knows it if somebody has said that every mortgage loan is a loan, and if there is an agreed meaning for "every … is a …".

RDFS has the words to say it. The rules for what follows are called **entailment**. *A entails B* means: whenever A is true, B is true too.

## An example

```turtle
ex:MortgageLoan rdfs:subClassOf ex:Loan .       # every mortgage loan is a loan
ex:borrower     rdfs:domain     ex:Loan .       # what has a borrower is a loan
ex:borrower     rdfs:range      ex:Customer .   # who is a borrower is a customer

ex:m20417 a ex:MortgageLoan ;                   # "a" means "is a"
          ex:borrower ex:quayside .
```

Under RDFS these facts follow, although nobody wrote them:

```turtle
ex:m20417   a ex:Loan .
ex:quayside a ex:Customer .
```

> [!IMPORTANT]
> `rdfs:range` is not a check. If you write that the borrower is *Tuesday*, RDFS does not complain. It concludes that Tuesday is a customer. For checks, see [SHACL](shacl.md).

## The steps of meaning

W3C has defined several levels. Each is called an **entailment regime**: a set of rules that says what follows.

![RDFS adds to RDF entailment, and that adds to simple entailment. D-entailment, with the values of datatypes, also adds to simple entailment.](../diagrams/steps-of-meaning-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![RDFS adds to RDF entailment, and that adds to simple entailment. D-entailment, with the values of datatypes, also adds to simple entailment.](../diagrams/steps-of-meaning-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![RDFS adds to RDF entailment, and that adds to simple entailment. D-entailment, with the values of datatypes, also adds to simple entailment.](../diagrams/steps-of-meaning-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![RDFS adds to RDF entailment, and that adds to simple entailment. D-entailment, with the values of datatypes, also adds to simple entailment.](../diagrams/steps-of-meaning-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

An arrow means "adds to". So [`rdfs`](../profiles/rdfs/rdfs.md) has everything of [`rdf-entailment`](../profiles/rdfs/rdf-entailment.md), and that has everything of [`simple-entailment`](../profiles/rdfs/simple-entailment.md).

| Level | What it adds | An example of what follows |
| --- | --- | --- |
| **Simple** | Only what the graph itself says. A *blank node*, a thing without a name, means "something" | From *the borrower of M-20417 is Quayside House Ltd* follows *M-20417 has a borrower* |
| **RDF** | The meaning of a few words of RDF | `ex:borrower` is a property |
| **RDFS** | Classes, subclasses, domain and range | M-20417 is a loan |
| **D** | Datatypes. You choose which ones the program knows | `"01"` and `"1"` are the same whole number |

## The profiles

| Token | What it is |
| --- | --- |
| [`simple-entailment`](../profiles/rdfs/simple-entailment.md), [`rdf-entailment`](../profiles/rdfs/rdf-entailment.md), [`rdfs`](../profiles/rdfs/rdfs.md), [`d-entailment`](../profiles/rdfs/d-entailment.md) | The levels without a version. W3C has given them addresses |
| [`rdf11-simple-entailment`](../profiles/rdfs/rdf11-simple-entailment.md), [`rdf11-rdf-entailment`](../profiles/rdfs/rdf11-rdf-entailment.md), [`rdfs11`](../profiles/rdfs/rdfs11.md) | The same as RDF 1.1 defines them |
| [`rdf12-simple-entailment`](../profiles/rdfs/rdf12-simple-entailment.md), [`rdf12-rdf-entailment`](../profiles/rdfs/rdf12-rdf-entailment.md), [`rdfs12`](../profiles/rdfs/rdfs12.md) | The same as the drafts of RDF 1.2 define them |
| [`datatypes-rdf11`](../profiles/rdfs/datatypes-rdf11.md), [`datatypes-rdf12`](../profiles/rdfs/datatypes-rdf12.md), [`datatypes-owl2-rl`](../profiles/rdfs/datatypes-owl2-rl.md) | Sets of datatypes that a program has to know |
| [`rdfs-plus`](../profiles/rdfs/rdfs-plus.md) | A name that one test uses, without a definition by W3C |

Use a version if you test. Use the name without a version if the difference doesn't matter, for example when you explain what a product does.

Two things to state in every claim:

- **The datatypes.** RDF 1.1 asks for two: plain text, and text with a language. All others are a choice of the product. So "supports RDFS" doesn't say that a program knows that `1.0` and `1.00` are the same number.
- **What is left out.** RDFS has an endless list of facts that are always true, about the words `rdf:_1`, `rdf:_2` and so on, which number the members of a collection. No program writes them all down. The specification explains how to work with a part of them.

## The versions

| Version | Status and date | What changed |
| --- | --- | --- |
| RDFS 1.0 | Standard, 10 February 2004 | The first finished version |
| RDFS 1.1 | **The standard**, 25 February 2014 | Follows RDF 1.1. A value that can't be right, such as the whole number `"abc"`, makes the whole graph a contradiction, if the program knows that datatype |
| RDFS 1.2 | **Draft**. Schema: Working Draft of 23 November 2026. Semantics: Candidate Recommendation Draft of 17 December 2026 | Rules for triple terms, the facts about facts of RDF 1.2 |

## The official tests

The tests are in [w3c/rdf-tests](https://github.com/w3c/rdf-tests). Each has a graph and a second graph, and asks: does the second follow, or not? Some ask if a graph is a contradiction. On 28 December 2026 we counted 48 for RDF 1.1 and 29 for RDF 1.2.

The set is small. It checks difficult corners more than daily use. Each test also names the datatypes that count.

## The official texts

- [RDF Schema 1.1](https://www.w3.org/TR/2014/REC-rdf-schema-20140225/): the words
- [RDF 1.1 Semantics](https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/): what follows. It is a mathematical text
- Drafts: [RDF 1.2 Schema](https://www.w3.org/TR/2026/WD-rdf12-schema-20261123/), [RDF 1.2 Semantics](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/)
- [W3C's addresses for entailment regimes](https://www.w3.org/ns/entailment/)

Next: [OWL 2](owl.md), if you need to say more than this.
