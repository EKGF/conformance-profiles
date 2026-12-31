---
title: Rules and Datalog
parent: The families
nav_order: 6
permalink: /families/rules/
description: "Rules: 'if this, then that'. Datalog, RIF, SPARQL 1.2 RL, SWRL, and the rule languages of well-known products."
---

# Rules and Datalog

A **rule** says: *if this is true, then that is true as well.* A program applies the rules to the facts until nothing new comes out.

## The problem

RDFS and OWL have ready-made meanings. But every organization has knowledge of its own. *If a company can't pay, all loans to the companies that it controls are at risk.* You want to write that down in one place, and not in the code of five programs.

## An example

Harbour Holding owns most of Harbour Property, and Harbour Property owns most of Quayside House Ltd. Who controls whom? In the usual style of Datalog:

```prolog
controls(X, Y) :- ownsMostOf(X, Y).
controls(X, Z) :- controls(X, Y), controls(Y, Z).
```

Read `:-` as "if", and the comma as "and". The second rule uses its own result. That is called **recursion**, and it is what makes rules strong: the chain may have any length. From two facts follow three: Harbour Holding controls Harbour Property, Harbour Property controls Quayside House Ltd, and Harbour Holding controls Quayside House Ltd.

The same rules in the draft of SPARQL 1.2 RL, for RDF data:

```text
PREFIX ex: <http://example.org/>
RULE { ?x ex:controls ?y } WHERE { ?x ex:ownsMostOf ?y }
RULE { ?x ex:controls ?z } WHERE { ?x ex:controls ?y . ?y ex:controls ?z }
```

## The names

| Name | What it is | Status and date |
| --- | --- | --- |
| **Datalog** | An idea from the research on databases, older than RDF. Many products have a language that is based on it | No standard, and no single definition |
| **RIF** (Rule Interchange Format) | A format to exchange rules between programs | **Standard** of W3C, 22 June 2010, second edition 5 February 2013 |
| **SPARQL 1.2 RL** | Rules that look like SPARQL, for RDF | **Draft**, Working Draft of 22 December 2026 |
| **SHACL rules** | Rules that belong to a [shape](shacl.md) | Note in 1.0, draft in 1.2 |
| **Notation3** | Rules and data in one text, see [its page](n3.md) | Report of a community |
| **Others** | SWRL, SPIN, and the rule languages of products | No standards, see [below](#other-rule-languages-that-you-may-meet) |

## The levels of Datalog

Because Datalog has no standard, this list describes levels. Each one adds something, and has a clear answer that doesn't depend on the order of the rules.

![Four levels of Datalog. Simple rules cannot use their own result. The second level adds recursion, the third adds not, the fourth adds count and sum. Five extras can be added to any level: calculations, named graphs, facts with more places, new things, and equality.](../diagrams/datalog-levels-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Four levels of Datalog. Simple rules cannot use their own result. The second level adds recursion, the third adds not, the fourth adds count and sum. Five extras can be added to any level: calculations, named graphs, facts with more places, new things, and equality.](../diagrams/datalog-levels-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Four levels of Datalog. Simple rules cannot use their own result. The second level adds recursion, the third adds not, the fourth adds count and sum. Five extras can be added to any level: calculations, named graphs, facts with more places, new things, and equality.](../diagrams/datalog-levels-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Four levels of Datalog. Simple rules cannot use their own result. The second level adds recursion, the third adds not, the fourth adds count and sum. Five extras can be added to any level: calculations, named graphs, facts with more places, new things, and equality.](../diagrams/datalog-levels-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

The four levels are [`datalog-nonrecursive`](../profiles/rules/datalog-nonrecursive.md), [`datalog-positive`](../profiles/rules/datalog-positive.md), [`datalog-stratified`](../profiles/rules/datalog-stratified.md) and [`datalog-stratified-aggregates`](../profiles/rules/datalog-stratified-aggregates.md).

**Why "stratified"?** Take the rule *a company is outside the group if Harbour Holding does not control it*. A program can only use it when it knows *everything* about control. So it works in layers, called strata: first who controls whom, then which companies are outside the group. If a rule says *A is true if A is not true*, there are no such layers, and the program should refuse it.

The same goes for counting: finish the list first, then count.

Besides a level, a product can have **extras**:

| Extra | What it adds |
| --- | --- |
| [`datalog-built-ins`](../profiles/rules/datalog-built-ins.md) | Filters and calculations, such as `Y = X + 1`. Take care: with recursion they can go on without an end |
| [`datalog-named-graphs`](../profiles/rules/datalog-named-graphs.md) | Rules that read or write a named graph of RDF |
| [`datalog-n-ary`](../profiles/rules/datalog-n-ary.md) | Facts with any number of places, such as a trip with a lorry, a start, an end and a day |
| [`datalog-skolem-terms`](../profiles/rules/datalog-skolem-terms.md) | New things that are made from known ones |
| [`datalog-equality`](../profiles/rules/datalog-equality.md) | `owl:sameAs` says that two names are for one thing |

How rules are written is another question. [`datalog-classic-syntax`](../profiles/rules/datalog-classic-syntax.md) is the style of the first example on this page.

## RIF

RIF is not one language but a small family. **Core** is the part that they share. It is close to Datalog, without "not" and without counting. **BLD** goes further with logic. **PRD** is for rules that do something, such as removing a fact. Programs exchange RIF as XML.

The list has [`rif-core`](../profiles/rules/rif-core.md), and [`rif-core-entailment`](../profiles/rules/rif-core-entailment.md) for the use of RIF rules inside a SPARQL query.

## SPARQL 1.2 RL

[`sparql12-rl`](../profiles/rules/sparql12-rl.md) has recursion, "not" in layers, calculations, and grouping with counts and sums. The first draft is of 9 December 2025, and its old address ends in `shacl12-rules`. It changes quickly, so always name the date.

The draft says what the results are only when the rules satisfy two conditions. Each variable has a value before a rule uses it: [`sparql12-rl-well-formed`](../profiles/rules/sparql12-rl-well-formed.md). And the rules fit in layers: [`sparql12-rl-stratified`](../profiles/rules/sparql12-rl-stratified.md).

It has nothing to do with [`owl2-rl`](../profiles/owl/owl2-rl.md). There, RL is a size of OWL 2.

## Other rule languages that you may meet

People wrote rules for this field long before there was a draft of SPARQL 1.2 RL. You find these languages in older ontologies, in articles and in products. We explain them here so that you recognize them. That they are on this page doesn't mean that this list has a profile for them.

### Proposals and formats

| Language | What it is | Status and date | What to know today |
| --- | --- | --- | --- |
| **SWRL** (Semantic Web Rule Language) | Rules that use the classes and properties of an [OWL](owl.md) ontology | Sent to W3C by its members on 21 May 2004. Not a standard | Still in use: there is an [editor for Protégé](https://github.com/protegeproject/swrltab), and Stardog and RDFox can read it |
| **SPIN** (SPARQL Inferencing Notation) | Rules and checks written in SPARQL, and stored as RDF | Sent to W3C by its members on 22 February 2011. Not a standard | For checks, use [SHACL](shacl.md). RDF4J stopped supporting SPIN in version 4.0 |
| **SHACL rules** | Rules that belong to a [shape](shacl.md) | [`shacl10-af`](../profiles/shacl/shacl10-af.md) is a note, [`shacl12-inference-rules`](../profiles/shacl/shacl12-inference-rules.md) is a draft | The two are not the same. Always say which one you mean |
| **RuleML** (Rule Markup Language) | A family of formats that write rules as XML | Made by a group of its own | The XML form of SWRL is based on it |

> [!WARNING]
> The authors of SWRL say it themselves: with rules added freely to OWL DL, no program can promise an answer to every question any more. So ask of each product which part of SWRL it supports.

### Languages of products

Well-known databases and toolkits for RDF have a way of their own to write rules. This is one small rule in several of them: *if one company owns most of another, it controls that company.*

| Product | How it writes rules | The example |
| --- | --- | --- |
| [Stardog](https://docs.stardog.com/inference-engine/user-defined-rules) | `IF` and `THEN`, with patterns of SPARQL. It also reads SWRL | `IF { ?x ex:ownsMostOf ?y } THEN { ?x ex:controls ?y }` |
| [Graphwise GraphDB](https://graphdb.ontotext.com/documentation/12.0/reasoning.html) | A file with a set of rules. The conditions are above a line, the conclusions below it | `x <ex:ownsMostOf> y`<br>`------`<br>`x <ex:controls> y` |
| [AllegroGraph](https://franz.com/agraph/support/documentation/prolog-tutorial.html) | Prolog, a language for logic, written in the style of Lisp | `(<-- (controls ?x ?y) (q- ?x !ex:ownsMostOf ?y))` |
| [Virtuoso](https://community.openlinksw.com/t/reasoning-with-owl-unionof-and-owl-intersectionof/3668) | SPARQL with the words of SPIN. Only in the commercial edition, says its maker | `CONSTRUCT { ?x ex:controls ?y } WHERE { ?x ex:ownsMostOf ?y }` |
| [RDFox](https://docs.oxfordsemantic.tech/7.7/reasoning.html) | Datalog, with triples between square brackets. It also reads SWRL. Profile: [`compat-rdfox-7.7-datalog`](../profiles/products/compat-rdfox-7.7-datalog.md) | `[?x, ex:controls, ?y] :- [?x, ex:ownsMostOf, ?y] .` |
| [Apache Jena](https://jena.apache.org/documentation/inference/), open source | Rules with an arrow | `[r1: (?x ex:ownsMostOf ?y) -> (?x ex:controls ?y)]` |
| [Eclipse RDF4J](https://rdf4j.org/documentation/programming/repository/), open source | A question in SPARQL that makes new facts, one rule at a time | `CONSTRUCT { ?x ex:controls ?y } WHERE { ?x ex:ownsMostOf ?y }` |

The idea is the same each time, and the text is not. If you change products, you will probably have to write your rules again. That is the problem that RIF wanted to solve, and that SPARQL 1.2 RL now tries to solve for RDF.

Before you put much knowledge in rules, ask three things: *can another product read them, does "not" work, and are new facts stored or calculated for each question?*

## The official tests

| Profile | Tests |
| --- | --- |
| Datalog levels | None from a standards body |
| [`rif-core`](../profiles/rules/rif-core.md) | [46 approved cases](https://www.w3.org/2005/rules/test/repository/CoreTests.xml). Most ask if one fact follows from a set of rules |
| [`sparql12-rl`](../profiles/rules/sparql12-rl.md) | 394 cases in [w3c/data-shapes](https://github.com/w3c/data-shapes), counted on 28 December 2026: 212 about writing, 86 about well-formed rules, 21 about layers and 75 about results |

## The texts

- Datalog: S. Ceri, G. Gottlob and L. Tanca, [What you always wanted to know about Datalog (and never dared to ask)](https://doi.org/10.1109/69.43410), 1989. S. Abiteboul, R. Hull and V. Vianu, [Foundations of Databases](http://webdam.inria.fr/Alice/), chapters 12 to 15, free to read
- [RIF Overview](https://www.w3.org/TR/2013/NOTE-rif-overview-20130205/), [RIF Core](https://www.w3.org/TR/2013/REC-rif-core-20130205/), [test cases](https://www.w3.org/TR/2013/NOTE-rif-test-20130205/)
- [SPARQL 1.2 RL](https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/), draft
- [SWRL](https://www.w3.org/submissions/SWRL/), [SPIN](https://www.w3.org/submissions/spin-overview/)

Next: [Notation3](n3.md), or [property graphs](property-graphs.md).
