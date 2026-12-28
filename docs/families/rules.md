---
title: Rules and Datalog
parent: The families
nav_order: 6
permalink: /families/rules/
description: "Rules: 'if this, then that'. Datalog, RIF and SPARQL 1.2 RL."
---

# Rules and Datalog

A **rule** says: *if this is true, then that is true as well.* A program applies the rules to the facts until nothing new comes out.

## The problem

RDFS and OWL have ready-made meanings. But every organization has knowledge of its own. *If a mill closes, every shop that depends on it is at risk.* You want to write that down in one place, and not in the code of five programs.

## An example

The mill supplies the wholesaler, and the wholesaler supplies the bakery. Who depends on whom? In the usual style of Datalog:

```prolog
dependsOn(X, Y) :- supplies(Y, X).
dependsOn(X, Z) :- dependsOn(X, Y), dependsOn(Y, Z).
```

Read `:-` as "if", and the comma as "and". The second rule uses its own result. That is called **recursion**, and it is what makes rules strong: the chain may have any length. From two facts follow three: the wholesaler depends on the mill, the bakery on the wholesaler, and the bakery on the mill.

The same rules in the draft of SPARQL 1.2 RL, for RDF data:

```text
PREFIX ex: <http://example.org/>
RULE { ?x ex:dependsOn ?y } WHERE { ?y ex:supplies ?x }
RULE { ?x ex:dependsOn ?z } WHERE { ?x ex:dependsOn ?y . ?y ex:dependsOn ?z }
```

## The names

| Name | What it is | Status and date |
| --- | --- | --- |
| **Datalog** | An idea from the research on databases, older than RDF. Many products have a language that is based on it | No standard, and no single definition |
| **RIF** (Rule Interchange Format) | A format to exchange rules between programs | **Standard** of W3C, 22 June 2010, second edition 5 February 2013 |
| **SPARQL 1.2 RL** | Rules that look like SPARQL, for RDF | **Draft**, Working Draft of 22 December 2026 |
| **SHACL rules** | Rules that belong to a [shape](shacl.md) | Note in 1.0, draft in 1.2 |
| **Notation3** | Rules and data in one text, see [its page](n3.md) | Report of a community |
| **SWRL** | Rules for OWL, a proposal from 2004 | Sent to W3C by its members on 21 May 2004. Not a standard |

## The levels of Datalog

Because Datalog has no standard, this list describes levels. Each one adds something, and has a clear answer that doesn't depend on the order of the rules.

```mermaid
flowchart TD
  A["datalog-nonrecursive"] -->|+ recursion| B["datalog-positive"]
  B -->|+ not| C["datalog-stratified"]
  C -->|+ count, sum| D["datalog-stratified-aggregates"]
  E["extras for each level:<br/>datalog-built-ins, datalog-named-graphs,<br/>datalog-n-ary, datalog-skolem-terms,<br/>datalog-equality"]
```

The four levels are [`datalog-nonrecursive`](../profiles/rules/datalog-nonrecursive.md), [`datalog-positive`](../profiles/rules/datalog-positive.md), [`datalog-stratified`](../profiles/rules/datalog-stratified.md) and [`datalog-stratified-aggregates`](../profiles/rules/datalog-stratified-aggregates.md).

**Why "stratified"?** Take the rule *a shop is safe if it does not depend on the mill*. A program can only use it when it knows *all* dependencies. So it works in layers, called strata: first everything about dependencies, then the shops that are safe. If a rule says *A is true if A is not true*, there are no such layers, and the program should refuse it.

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
- [SWRL](https://www.w3.org/submissions/SWRL/)

Next: [Notation3](n3.md), or [property graphs](property-graphs.md).
