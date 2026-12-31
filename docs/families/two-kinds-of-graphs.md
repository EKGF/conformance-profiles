---
title: Two kinds of graphs
parent: The families
nav_order: 10
permalink: /families/two-kinds-of-graphs/
description: RDF and property graphs side by side, what each is good at, and why there is no standard bridge.
---

# Two kinds of graphs

RDF and property graphs both store things and connections. They come from different questions. RDF asks: *how can many organizations share facts?* Property graphs ask: *how can an application store and search a network?*

## The same facts, twice

*Harbour Property has owned Quayside House Ltd since 2021.*

As a property graph, `since` is a detail of the connection:

![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the detail since 2021.](../diagrams/owns-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the detail since 2021.](../diagrams/owns-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the detail since 2021.](../diagrams/owns-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![A company with the name Harbour Property, connected to a company with the name Quayside House Ltd. The connection is OWNS, with the detail since 2021.](../diagrams/owns-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

In RDF every fact is a triple, and a triple has no room for a detail. There are two ways out. In RDF 1.1 you make the share in the company a thing of its own:

```turtle
ex:share1 a ex:Share ;
          ex:owner   ex:harbour ;
          ex:company ex:quayside ;
          ex:since   2021 .
```

In the draft of RDF 1.2 you can add facts about the fact:

```turtle
ex:harbour ex:owns ex:quayside {| ex:since 2021 |} .
```

## Side by side

| | RDF | Property graphs |
| --- | --- | --- |
| Names of things | Unique in the world: an IRI | Unique inside one database |
| Smallest piece | One fact, a triple | A node or an edge, with its properties |
| Details on a connection | With an extra thing, or with RDF 1.2 (draft) | Built in |
| Same connection twice | No. A fact is there or it isn't | Yes, as two edges |
| Meaning of the words | Can be part of the data, in logic that any reasoner can use: [RDFS](rdfs.md) and [OWL](owl.md) | In documents for people, or in the code of the application |
| Checking data | [SHACL](shacl.md) | Limited in the first edition of GQL, say the authors of the proposal [PG-Schema](https://arxiv.org/abs/2211.10962) |
| Language for queries | [SPARQL](sparql.md) | [GQL, openCypher, Gremlin and others](property-graphs.md) |
| Standard format for files | Several | None |
| Who makes the standards | W3C, free to read | ISO and IEC, to be bought |

## What each is good at

**RDF** is at its best when data comes from many places and has to fit together, when [programs must be able to work with the meaning of the words](#meaning-that-a-program-can-use), or when others should be able to use the data without asking you.

**Property graphs** are at their best when one application stores a network, when connections have many details, or when most questions are about paths.

These are tendencies, not limits. Both can do a good part of the other's work, and many organizations have both.

## Meaning that a program can use

Almost every organization writes down what its words mean: in a glossary, a data dictionary, or a comment in a database. That is text. A person can understand it, and an AI model can interpret it. For other programs it is only a row of letters.

In the world of RDF you can also write the meaning as **logic**. This is called **machine-readable meaning**. As text you write: *a mortgage loan is a loan, and a loan is never a building.* As logic you write:

```turtle
ex:MortgageLoan rdfs:subClassOf   ex:Loan .
ex:Loan         owl:disjointWith  ex:Building .
```

| | Meaning as text | Meaning as logic |
| --- | --- | --- |
| Who can use it | People, and AI models that interpret the text | Also any program that knows the standard |
| What happens with *M-20417 is a mortgage loan* | Somebody has to know that it is a loan, or has to program it | The program concludes that it is a loan |
| What happens if someone also writes *M-20417 is a building* | Nothing, until somebody notices | The program reports a contradiction |

The program does not have to know anything about banking. It only knows the logic of the standard, so the same program works for loans, medicines or aircraft parts. Such a program is called a **reasoner** or a **rule engine**. You don't have to build one. Examples are [HermiT](http://www.hermit-reasoner.com/) for OWL 2, [RDFox](https://docs.oxfordsemantic.tech/7.7/reasoning.html), and the open-source [inference-engine](https://github.com/legra-ai/inference-engine) for RDFS, OWL 2 RL and rules.

Logic does not replace the text. It says only what you put in it: the two lines of the example don't say what interest is. So good vocabularies have both, a definition for people and logic for programs.

With property graphs you can build something like this too. But we know of no standard for writing the meaning, so it works only with the product or the application that you made it for.

## There is no standard bridge

Can you turn one into the other? For a given case, yes. But there is no standard that says how, so each tool makes its own choices, and the way back may not give you what you started with. Hard points are:

- What becomes of a detail on an edge, or of two equal edges?
- Which IRI does a node get?
- Is `name: Harbour Property` a property, or an edge to a value?
- What happens to a fact about a fact about a fact?

What does exist:

| Text | Date | What it is |
| --- | --- | --- |
| [Reconciliation of RDF\* and Property Graphs](https://arxiv.org/abs/1409.3288) | September 2014 | An early article with translations in both directions |
| [RDF-star and SPARQL-star](https://w3c-cg.github.io/rdf-star/cg-spec/2021-12-17.html) | 17 December 2021 | Report of a Community Group at W3C about facts about facts. RDF 1.2 took up the idea in another form. Profile: [`rdf-star-2021`](../profiles/rdf/rdf-star-2021.md) |
| [OneGraph](https://arxiv.org/abs/2110.13348) | 26 October 2021 | An article, *Graph? Yes! Which one? Help!*, that proposes one model for both |
| [Translating RDF 1.2 Graphs to Property Graphs](https://arxiv.org/abs/2610.33499) | 24 October 2026 | An article with three translations. One loses nothing. The most compact one loses some of it |

> [!NOTE]
> W3C also has a draft called [RDF 1.2 Interoperability](https://www.w3.org/TR/2026/DNOTE-rdf12-interop-20260723/) (23 July 2026). Despite its name it is not about property graphs. It is about the two levels of RDF 1.2, Full and Basic.

If you need both worlds in one project, write down your own translation, test it in both directions, and treat it as part of your design.
