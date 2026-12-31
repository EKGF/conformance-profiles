---
title: "What the words mean"
parent: Start here
nav_order: 2
permalink: /start/meaning/
description: "Step 2: two departments use the same words for different things. How to write down the meaning so that programs can use it."
---

# What the words mean

*Step 2 of 6. The standards: RDFS and OWL.*

Two things in our data look clear to one department, and wrong to another.

**"How many loans do they have?"** The mortgage department says two. *Business loans? Those aren't ours.* The risk committee wants to hear four.

**"Quayside House"** is a building. It is also a company, Quayside House Ltd, which was set up to own that one building. That is normal in property finance, and it is easy to mix them up. A mortgage is on the building. If somebody enters the company there, the bank looks for its security in the wrong place.

## A glossary is not enough

Most banks write down what their words mean: *"Mortgage: a loan that is secured by real estate."* That helps people. But for an ordinary program it is just a row of letters.

In the RDF world you can also write the meaning as **logic**:

- *Every mortgage is a loan. Every business loan is a loan.*
- *What a mortgage is on, is a building.*
- *A company is never a building.*

These are facts too, with three parts, in the same graph. The difference is that words such as *"every … is a …"* and *"is never"* have a fixed meaning, which is written in the standard. So every program that knows the standard can work with them. This is called **machine-readable meaning**.

## What it gives you

| In the data | What the program can now say |
| --- | --- |
| M-20417 is a mortgage, and C-0093 is a business loan | Both are loans. Whoever asks for loans gets both, and neither department has to change its words |
| Somebody enters a mortgage on *Quayside House Ltd* | That can't be right. It would be a building, but it is a company |

The program knows nothing about banking. It only knows the logic. That is why the same program also works for medicines or aircraft parts.

## Two standards, simple and precise

- **RDFS** is for simple statements, such as *every mortgage is a loan*.
- **OWL** is for more precise ones, such as *a company is never a building*, or *a loan has exactly one currency*.

A set of such definitions is called an **ontology**. A program that works out what follows from it is a **reasoner**. The financial industry has a large one of its own: **[FIBO](../families/vocabularies.md#fibo-the-words-of-finance)**, with definitions for legal entities, ownership, control, loans and much more. So you don't have to start from nothing.

FIBO is also more precise than this page. There, a mortgage is the agreement about the building, and the loan is a *loan secured by real estate*. We follow daily speech here, to keep it short.

## What you know now

- Meaning can be text for people, or logic that programs can use. Good projects have both.
- Departments can keep their own words, if you write down how those words relate.
- With the logic, a program finds facts that nobody entered, and mistakes that nobody noticed.

## For the curious

```turtle
@prefix ex:   <https://id.example.org/def/> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix owl:  <http://www.w3.org/2002/07/owl#> .

ex:Mortgage     rdfs:subClassOf  ex:Loan .       # every mortgage is a loan
ex:BusinessLoan rdfs:subClassOf  ex:Loan .
ex:mortgageOn   rdfs:range       ex:Building .   # what a mortgage is on, is a building
ex:Company      owl:disjointWith ex:Building .   # a company is never a building
```

More on the pages [RDFS](../families/rdfs.md) and [OWL 2](../families/owl.md).

Next: [What nobody wrote down](rules.md).
