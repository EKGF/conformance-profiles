---
title: Graph standards, explained
permalink: /
description: What the names in the graph world mean, how the standards belong together, and how to test a product against them.
---

# Graph standards, explained

RDF, OWL, SPARQL, SHACL, GQL: what the names mean, and how they belong together.

## Where do you want to start?

The graph world has many names, and most of them have versions and parts. This site says in plain English what each one is for, how they belong together, and how to say exactly which one a product supports.

<div class="grid cards" markdown>

-   :material-book-open-variant: **I am new here**

    [Start here](start/README.md): six short pages with one story, about a bank and a group of companies that can't pay. You don't have to be a programmer. For a single word there is the [word list](guide/words.md).

-   :material-sign-direction: **I have to choose**

    Start with [Which standard do I need?](choose.md) Then read the page of the family that fits.

-   :material-test-tube: **I want to test a product**

    Read [how to read a claim](guide/read-a-claim.md) and [what tests say](guide/what-tests-say.md). Then pick from [all profiles](profiles/README.md).

</div>

## The map

A **graph** here is not a chart. It is data made of things and the connections between them: *Harbour Property owns Quayside House Ltd, and Quayside House Ltd borrowed from the bank.*

![Harbour Property, a company, owns Quayside House Ltd, also a company. Quayside House Ltd borrowed from the bank, the lender.](diagrams/small-graph-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Harbour Property, a company, owns Quayside House Ltd, also a company. Quayside House Ltd borrowed from the bank, the lender.](diagrams/small-graph-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Harbour Property, a company, owns Quayside House Ltd, also a company. Quayside House Ltd borrowed from the bank, the lender.](diagrams/small-graph-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Harbour Property, a company, owns Quayside House Ltd, also a company. Quayside House Ltd borrowed from the bank, the lender.](diagrams/small-graph-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

The standards for such data form two worlds. Select a box to read about it.

## The world of RDF

**RDF** and most of what is built on it come from W3C, the organization that makes the standards of the Web. An arrow means "is the base of".

What makes this world special is **machine-readable meaning**. Many organizations write down what their words mean, but as text for people. Here you can also write it as logic, so that a program can draw conclusions from it and find contradictions. [An example shows the difference](families/two-kinds-of-graphs.md#meaning-that-a-program-can-use).

![RDF is the base of four groups. For what words mean: RDFS, which is the base of OWL 2. To find and change facts: SPARQL. To check whether data is complete and correct: SHACL. For rules of your own: SPARQL 1.2 RL, a draft, and Notation3, from a community. RDFS, OWL 2, SPARQL and SHACL are standards.](diagrams/rdf-world-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![RDF is the base of four groups. For what words mean: RDFS, which is the base of OWL 2. To find and change facts: SPARQL. To check whether data is complete and correct: SHACL. For rules of your own: SPARQL 1.2 RL, a draft, and Notation3, from a community. RDFS, OWL 2, SPARQL and SHACL are standards.](diagrams/rdf-world-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![RDF is the base of four groups. For what words mean: RDFS, which is the base of OWL 2. To find and change facts: SPARQL. To check whether data is complete and correct: SHACL. For rules of your own: SPARQL 1.2 RL, a draft, and Notation3, from a community. RDFS, OWL 2, SPARQL and SHACL are standards.](diagrams/rdf-world-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![RDF is the base of four groups. For what words mean: RDFS, which is the base of OWL 2. To find and change facts: SPARQL. To check whether data is complete and correct: SHACL. For rules of your own: SPARQL 1.2 RL, a draft, and Notation3, from a community. RDFS, OWL 2, SPARQL and SHACL are standards.](diagrams/rdf-world-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

**Rules** (*if this, then that*) are used with RDF and outside it. The common idea behind them is called **Datalog**, and it is older than RDF. W3C also has **RIF**, a standard to exchange rules between programs. It is not built on RDF, but it can be used with it. [Rules and Datalog](families/rules.md) says more, also about SWRL and the rule languages of products.

**Shared vocabularies** are ready-made words for RDF data. SKOS is for lists of terms, DCAT for catalogues, DPROD for data products, PROV for where something came from, and ODRL for what you may do with it. FIBO has the words of finance. [See what each is for](families/vocabularies.md).

## The world of property graphs

In a **property graph** a connection can have details of its own, such as *since 2021*. The standards GQL and SQL/PGQ come from ISO, the International Organization for Standardization, and IEC. Next to them there are several other languages, some of them older.

![Property graphs are the base of three groups. Standards of ISO and IEC: GQL and SQL/PGQ. Open to everyone, but no standard: openCypher and Gremlin. Languages of products: Cypher of Neo4j, PGQL of Oracle and GSQL of TigerGraph.](diagrams/property-graph-world-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Property graphs are the base of three groups. Standards of ISO and IEC: GQL and SQL/PGQ. Open to everyone, but no standard: openCypher and Gremlin. Languages of products: Cypher of Neo4j, PGQL of Oracle and GSQL of TigerGraph.](diagrams/property-graph-world-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Property graphs are the base of three groups. Standards of ISO and IEC: GQL and SQL/PGQ. Open to everyone, but no standard: openCypher and Gremlin. Languages of products: Cypher of Neo4j, PGQL of Oracle and GSQL of TigerGraph.](diagrams/property-graph-world-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Property graphs are the base of three groups. Standards of ISO and IEC: GQL and SQL/PGQ. Open to everyone, but no standard: openCypher and Gremlin. Languages of products: Cypher of Neo4j, PGQL of Oracle and GSQL of TigerGraph.](diagrams/property-graph-world-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

No standard connects the two worlds. [Two kinds of graphs](families/two-kinds-of-graphs.md) compares them.

## The families

| Family | The question that it answers | State on 28 December 2026 |
| --- | --- | --- |
| [RDF and its formats](families/rdf.md) | How do I write down facts, so that any program can read them? | 1.1 is the standard, 1.2 is a draft |
| [RDFS and what follows](families/rdfs.md) | What do the words in my data mean, in simple terms, and which facts follow from others? | 1.1 is the standard, 1.2 is a draft |
| [OWL 2](families/owl.md) | How do I define words precisely, and find contradictions? | Standard since 2009, second edition 2012 |
| [SPARQL](families/sparql.md) | How do I ask questions of RDF data, and change it? | 1.1 is the standard, 1.2 is a draft |
| [SHACL](families/shacl.md) | Is my data complete and correct? | 1.0 is the standard, 1.2 is a draft |
| [Rules and Datalog](families/rules.md) | How do I say "if this, then that"? | RIF is a standard, SPARQL 1.2 RL is a draft, Datalog has no standard |
| [Notation3](families/n3.md) | How do I write rules and data in the same text? | Report of a community, no standard |
| [Shared vocabularies](families/vocabularies.md) | Which words can I share with others, for datasets, origin, permission and more? | SKOS, Dublin Core, DCAT, PROV, ODRL and four parts of FIBO are standards, DPROD is a beta version, PROF and EARL are Notes |
| [Property graphs](families/property-graphs.md) | How do I store and search connections that have details of their own? | GQL and SQL/PGQ are standards. The other languages are not |
| [Copies of products](families/products.md) | Does a new program do the same as the one that I have? | Not standards at all |

## Why a list of profiles

"Our product supports OWL" sounds clear, but it isn't. OWL 2 has several sizes and two ways to say what follows from the data. So a buyer, a test and a product may each mean something else.

A **profile** is a named set of rules that a document or a product can follow: a whole standard, a part of one, or one version of it. This site gives each profile a short name, called a **token**, and a page of its own. For example:

- [`owl2-el`](profiles/owl/owl2-el.md) is one of the smaller sizes of OWL 2.
- [`sparql11-query`](profiles/sparql/sparql11-query.md) is the query language of SPARQL 1.1.
- [`rdf11-turtle`](profiles/rdf/rdf11-turtle.md) is one file format for RDF 1.1.

With such names a claim becomes something that you can check: *this product, version 3.2, evaluates [`sparql11-query`](profiles/sparql/sparql11-query.md).*

## Read on

- [Which standard do I need?](choose.md)
- [All families](families/README.md)
- [All profiles](profiles/README.md)
- [How to read "conforms to X"](guide/read-a-claim.md)
- [What a test suite says, and what it doesn't](guide/what-tests-say.md)
- [How to use the list in a product](guide/use-the-list.md)
- [How to add a profile](guide/add-a-profile.md)

The Enterprise Knowledge Graph Forum (EKGF) maintains this list.
