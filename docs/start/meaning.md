---
title: "What the words mean"
parent: Start here
nav_order: 2
permalink: /start/meaning/
description: "Step 2: why a program does not know that a bakery is a shop, and how to tell it."
---

# What the words mean

*Step 2 of 6. The standards: RDFS and OWL.*

We want to warn all *shops*. The kiosk is in the data as a shop. The bakery is in the data as a bakery.

You know that a bakery is a shop. The program does not. It would warn the kiosk and forget the bakery.

## Text is not enough

Most organizations write down what their words mean: *"Bakery: a shop that bakes and sells bread."* That helps people. But for an ordinary program it is just a row of letters.

In the RDF world you can also write the meaning as **logic**:

- *Every bakery is a shop.*
- *Nothing is both a shop and a person.*

These are facts too, with the same three parts, in the same graph. The difference is that the words *"is a kind of"* and *"nothing is both"* have a fixed meaning, which is written in the standard. So every program that knows the standard can work with them. This is called **machine-readable meaning**.

## What it gives you

| You have | The program can now say |
| --- | --- |
| *De Korenaar is a bakery* | So it is a shop. It gets the warning |
| Somebody types that *Ada is a shop*, and she is also in the data as a person | That can't be right: a contradiction |

The program knows nothing about bread. It only knows the logic. That is why the same program also works for medicines, aircraft parts or bank accounts.

## Two standards, simple and precise

- **RDFS** is for simple statements, such as *every bakery is a shop*.
- **OWL** is for precise ones, such as *nothing is both a shop and a person*, or *a shop has exactly one owner*.

A set of such definitions is called an **ontology**. A program that works out what follows from it is a **reasoner**.

## What you know now

- Meaning can be text for people, or logic that programs can use. Good projects have both.
- With the logic, a program finds facts that nobody typed in, and contradictions that nobody noticed.

## For the curious

```turtle
@prefix ex:   <http://example.org/> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix owl:  <http://www.w3.org/2002/07/owl#> .

ex:Bakery rdfs:subClassOf  ex:Shop .     # every bakery is a shop
ex:Shop   owl:disjointWith ex:Person .   # nothing is both
```

More on the pages [RDFS](../families/rdfs.md) and [OWL 2](../families/owl.md).

Next: [What nobody wrote down](rules.md).
