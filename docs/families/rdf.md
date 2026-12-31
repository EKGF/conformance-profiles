---
title: RDF and its formats
parent: The families
nav_order: 1
permalink: /families/rdf/
description: "RDF: facts in three parts, and the file formats that carry them."
---

# RDF and its formats

**RDF** (Resource Description Framework) is a way to write down facts so that programs of different makers understand them in the same way.

## The problem

Two banks merge, and both have data about companies and loans. One calls a column `borrower`, the other `client_no`. One uses the number 1003 for a company, the other uses 1003 for a loan. Before they can join their data, somebody has to explain all of it.

RDF solves this with two ideas:

1. Every fact has the same form: **subject, predicate, object**. *Harbour Property – owns – Quayside House Ltd.* Such a fact is called a **triple**.
2. Things and relations get an identifier that is unique in the whole world. It is called an **IRI**, which looks like a web address.

A set of triples is a **graph**. Several graphs, each with a name, form a **dataset**.

## An example

```turtle
@prefix ex:  <http://example.org/> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .

ex:harbour   ex:name    "Harbour Property"@en ;
             ex:owns    ex:quayside .
ex:quayside  ex:name    "Quayside House Ltd"@en ;
             ex:founded "1998"^^xsd:integer .
```

This text has four triples. `ex:` is short for `http://example.org/`. The parts in quotes are **literals**: values, here with a language (`@en`, English) or a type of value (`xsd:integer`, a whole number). The type of a value is called its **datatype**.

The same first fact in another format, N-Triples:

```text
<http://example.org/harbour> <http://example.org/name> "Harbour Property"@en .
```

Other text, same fact. That is the point of RDF: the *facts* are the standard, and you choose the format.

## The formats

| Format and profiles | Good for | Whole datasets? |
| --- | --- | --- |
| **Turtle** [`rdf11-turtle`](../profiles/rdf/rdf11-turtle.md), [`rdf12-turtle`](../profiles/rdf/rdf12-turtle.md) | People who read and write RDF | No, one graph |
| **TriG** [`rdf11-trig`](../profiles/rdf/rdf11-trig.md), [`rdf12-trig`](../profiles/rdf/rdf12-trig.md) | Turtle with several named graphs | Yes |
| **N-Triples** [`rdf11-n-triples`](../profiles/rdf/rdf11-n-triples.md), [`rdf12-n-triples`](../profiles/rdf/rdf12-n-triples.md) | Large files, one fact on each line | No, one graph |
| **N-Quads** [`rdf11-n-quads`](../profiles/rdf/rdf11-n-quads.md), [`rdf12-n-quads`](../profiles/rdf/rdf12-n-quads.md) | The same, with the name of a graph on each line | Yes |
| **RDF/XML** [`rdf11-xml`](../profiles/rdf/rdf11-xml.md), [`rdf12-xml`](../profiles/rdf/rdf12-xml.md) | Programs that work with XML. The oldest format | No, one graph |
| **JSON-LD** [`json-ld11`](../profiles/rdf/json-ld11.md), [`json-ld11-api`](../profiles/rdf/json-ld11-api.md) | Programs that work with JSON | Yes |

Four of them are close relatives. An arrow means "is extended by": the second one adds something to the first.

![N-Triples is extended by Turtle and by N-Quads. Turtle is extended by TriG.](../diagrams/rdf-formats-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![N-Triples is extended by Turtle and by N-Quads. Turtle is extended by TriG.](../diagrams/rdf-formats-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![N-Triples is extended by Turtle and by N-Quads. Turtle is extended by TriG.](../diagrams/rdf-formats-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![N-Triples is extended by Turtle and by N-Quads. Turtle is extended by TriG.](../diagrams/rdf-formats-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

**RDFa** puts RDF in web pages. The list has no profile for it yet.

## The versions

| Version | Status and date | What changed |
| --- | --- | --- |
| RDF 1.0 | Standard, 22 February 1999, revised on 10 February 2004 | The start: triples, and RDF/XML |
| RDF 1.1 | **The standard**, 25 February 2014 | IRIs with letters of all languages, a datatype for every literal, datasets, and the formats Turtle, TriG, N-Triples and N-Quads |
| RDF 1.2 | **Draft**. Its main text is a Candidate Recommendation Draft of 16 November 2026 | Facts about facts, and the direction of a text |

### Facts about facts

*Harbour Property owns Quayside House Ltd* is a fact. *The company register said so in 2021* is a fact about that fact. RDF 1.1 has no short way to write it. RDF 1.2 has the **triple term**: a triple used as a value inside another triple. In the draft of Turtle 1.2 you can write:

```turtle
ex:harbour ex:owns ex:quayside {| ex:saidBy ex:companyRegister ; ex:year 2021 |} .
```

Some products have an older form of this idea, [`rdf-star-2021`](../profiles/rdf/rdf-star-2021.md). It is not the same.

### The direction of a text

Arabic and Hebrew run from right to left. In RDF 1.2 a text can say so: `"שלום"@he--rtl`. A page that shows it then knows on which side to begin.

### Two levels in RDF 1.2

A product can support **Full** ([`rdf12`](../profiles/rdf/rdf12.md)), or **Basic** ([`rdf12-basic`](../profiles/rdf/rdf12-basic.md)), which leaves out triple terms. All RDF 1.1 data is also valid as Basic, and all Basic data is valid as Full.

![RDF 1.1 is a profile of RDF 1.2 Basic, and that is a profile of RDF 1.2 Full.](../diagrams/rdf-versions-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![RDF 1.1 is a profile of RDF 1.2 Basic, and that is a profile of RDF 1.2 Full.](../diagrams/rdf-versions-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![RDF 1.1 is a profile of RDF 1.2 Basic, and that is a profile of RDF 1.2 Full.](../diagrams/rdf-versions-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![RDF 1.1 is a profile of RDF 1.2 Basic, and that is a profile of RDF 1.2 Full.](../diagrams/rdf-versions-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

## How to pick a profile

Name the *format* and the *version*, because that is what a product reads or writes. The profiles [`rdf11`](../profiles/rdf/rdf11.md) and [`rdf12`](../profiles/rdf/rdf12.md) are about the facts themselves. W3C's own text says that programs don't conform to it directly. They conform to a specification that uses it, such as Turtle.

A program that reads a format and one that writes it are two different things. Say which one you mean.

## The official tests

W3C's community keeps the tests in one place, [w3c/rdf-tests](https://github.com/w3c/rdf-tests). They ask: is this file correct, is this file wrong, and which triples are in it? We counted them on 28 December 2026.

| Format | RDF 1.1 | RDF 1.2, extra |
| --- | ---: | ---: |
| Turtle | 313 | 109 |
| TriG | 357 | 64 |
| N-Triples | 70 | 75 |
| N-Quads | 87 | 72 |
| RDF/XML | 166 | 31 |

A product for 1.2 has to pass the tests for 1.1 too. JSON-LD has [its own tests](https://github.com/w3c/json-ld-api/tree/main/tests), 1,284 in total, of which 468 are about reading it as RDF.

## The official texts

- RDF 1.1: [Concepts](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/), [Turtle](https://www.w3.org/TR/2014/REC-turtle-20140225/), [TriG](https://www.w3.org/TR/2014/REC-trig-20140225/), [N-Triples](https://www.w3.org/TR/2014/REC-n-triples-20140225/), [N-Quads](https://www.w3.org/TR/2014/REC-n-quads-20140225/), [RDF/XML](https://www.w3.org/TR/2014/REC-rdf-syntax-grammar-20140225/)
- A friendly start: [RDF 1.1 Primer](https://www.w3.org/TR/2014/NOTE-rdf11-primer-20140624/)
- RDF 1.2, drafts: [Concepts](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/), [Turtle](https://www.w3.org/TR/2026/WD-rdf12-turtle-20261218/), [What's New](https://www.w3.org/TR/2026/DNOTE-rdf12-new-20260714/)
- JSON-LD 1.1, standard since 16 July 2020: [syntax](https://www.w3.org/TR/2020/REC-json-ld11-20200716/), [processing](https://www.w3.org/TR/2020/REC-json-ld11-api-20200716/)

Next: [what the words in the data mean](rdfs.md), or [how to ask questions](sparql.md).
