---
title: SHACL
parent: The families
nav_order: 5
permalink: /families/shacl/
description: "SHACL: describing what data must look like, and getting a report of what is wrong."
---

# SHACL

**SHACL** (Shapes Constraint Language) describes what RDF data must look like. A program compares the data with that description and reports what is wrong.

## The problem

RDF lets everybody say anything. That is good for collecting data, and bad for using it. A program that adds up all loans needs the amount of each loan: exactly one, and as a number. Somebody has to check.

## An example

A description is called a **shape**. This one says that every loan has exactly one amount, and that its borrower is a customer.

```turtle
@prefix ex: <http://example.org/> .
@prefix sh: <http://www.w3.org/ns/shacl#> .

ex:LoanShape a sh:NodeShape ;
    sh:targetClass ex:Loan ;            # check every loan
    sh:property [
        sh:path     ex:amount ;
        sh:minCount 1 ;
        sh:maxCount 1 ;
        sh:message  "A loan needs one amount." ] ;
    sh:property [
        sh:path  ex:borrower ;          # who borrowed the money
        sh:class ex:Customer ] .
```

For a loan without an amount the answer is a **validation report**, also in RDF. Shortened, it looks like this:

```turtle
[] a sh:ValidationReport ;
   sh:conforms false ;
   sh:result [
       a sh:ValidationResult ;
       sh:focusNode     ex:c0107 ;
       sh:resultPath    ex:amount ;
       sh:resultMessage "A loan needs one amount." ;
       sh:resultSeverity sh:Violation ;
       sh:sourceConstraintComponent sh:MinCountConstraintComponent ] .
```

So the result is more than yes or no. It says which thing is wrong, and why.

## SHACL 1.0

| Part and profile | What it adds | Status and date |
| --- | --- | --- |
| Core [`shacl10-core`](../profiles/shacl/shacl10-core.md) | Shapes, the usual checks, the report | **Standard**, 20 July 2017 |
| SHACL-SPARQL [`shacl10-sparql`](../profiles/shacl/shacl10-sparql.md) | Checks of your own, written as a SPARQL query | **Standard**, in the same document |
| Advanced Features [`shacl10-af`](../profiles/shacl/shacl10-af.md) | Calculated values, functions, rules | Note, 8 June 2017 |
| JavaScript Extensions [`shacl10-js`](../profiles/shacl/shacl10-js.md) | The same ideas in JavaScript | Note, 8 June 2017 |
| Compact Syntax [`shacl10-compact-syntax`](../profiles/shacl/shacl10-compact-syntax.md) | A short form that is easier to write | Draft of a community |

A **Note** of W3C is a published text that is not a standard. So "supports SHACL" means the first line, and perhaps the second. Ask about the rest.

## SHACL 1.2

SHACL 1.2 is a **draft**. The work is now divided into documents that a product can support one by one.

![The parts SPARQL, Expressions, Rules and Profiling of SHACL 1.2 each require Core. The part UI, for forms and pages, stands beside them.](../diagrams/shacl-parts-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![The parts SPARQL, Expressions, Rules and Profiling of SHACL 1.2 each require Core. The part UI, for forms and pages, stands beside them.](../diagrams/shacl-parts-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![The parts SPARQL, Expressions, Rules and Profiling of SHACL 1.2 each require Core. The part UI, for forms and pages, stands beside them.](../diagrams/shacl-parts-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![The parts SPARQL, Expressions, Rules and Profiling of SHACL 1.2 each require Core. The part UI, for forms and pages, stands beside them.](../diagrams/shacl-parts-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

An arrow means "requires".

| Part | What it is for | Working Draft of |
| --- | --- | --- |
| [`shacl12-core`](../profiles/shacl/shacl12-core.md) | Shapes, checks, report | 17 December 2026 |
| [`shacl12-sparql`](../profiles/shacl/shacl12-sparql.md) | Checks, values and functions written in SPARQL | 19 November 2026 |
| [`shacl12-sparql-validation`](../profiles/shacl/shacl12-sparql-validation.md) | One of its three parts: checks | 19 November 2026 |
| [`shacl12-sparql-node-expr`](../profiles/shacl/shacl12-sparql-node-expr.md) | One of its three parts: values | 19 November 2026 |
| [`shacl12-sparql-functions`](../profiles/shacl/shacl12-sparql-functions.md) | One of its three parts: functions | 19 November 2026 |
| [`shacl12-node-expr`](../profiles/shacl/shacl12-node-expr.md) | **Node expressions**: small calculations inside a shape | 16 November 2026 |
| [`shacl12-inference-rules`](../profiles/shacl/shacl12-inference-rules.md) | Rules that add facts | 18 December 2026 |
| [`shacl12-profiling`](../profiles/shacl/shacl12-profiling.md) | Describing and packaging profiles, with shapes | 15 December 2026 |
| [`shacl12-ui`](../profiles/shacl/shacl12-ui.md) | Forms and pages made from shapes | 23 December 2026 |
| [`shacl12-union`](../profiles/shacl/shacl12-union.md) | All six together. It is our name, not a document of W3C | |

What is new compared with 1.0, among other things:

- Checks on facts about facts, the new part of RDF 1.2.
- Targets that are a shape themselves: *check everything that looks like this*.
- Lists of allowed classes and datatypes in one check.
- A message and a severity for a single check.

A product can have one of the three SPARQL parts without the others. The specification says so, and the tests say which part they need.

A new compact form was planned too, [`shacl12-compact-syntax`](../profiles/shacl/shacl12-compact-syntax.md). On 28 December 2026 the working group's page lists it as abandoned.

> [!NOTE]
> The names are not yet settled. In the drafts, rules have moved between documents. For example, W3C's address that ends in `shacl12-rules` now leads to SPARQL 1.2 RL, which is no part of SHACL. In this list it is [`sparql12-rl`](../profiles/rules/sparql12-rl.md), on the page about [rules](rules.md).

## SHACL and what follows

Does a shape for loans also check M-20417, which is only called a mortgage loan? In SHACL, *yes*, if the data also says that `ex:MortgageLoan` is a subclass of `ex:Loan`. SHACL knows that one relation of RDFS. It doesn't use other facts that would follow, unless they are derived first. A set of shapes can ask for that, and a product may refuse. Two products can give different reports for this reason alone. So say in a test whether facts were derived first, and how.

## The official tests

The tests are in [w3c/data-shapes](https://github.com/w3c/data-shapes). A test has data, shapes and the expected report. On 28 December 2026 we counted:

| Part | 1.0 | 1.2 |
| --- | ---: | ---: |
| Core | 98 | 173 |
| SPARQL | 22 | 100 |
| – validation | – | 89 |
| – node expressions | – | 5 |
| – functions | – | 5 |
| Node expressions | – | 284 |
| Inference rules | – | 48 |
| User interfaces | – | 4 |
| Profiling | – | none yet |

One of the 100 SPARQL cases for 1.2 needs only Core. The compact syntax has 32 pairs of texts, the same ones for 1.0 and 1.2.

The suite has two levels. **Full** means that the whole report is right. **Partial** means that only the answer "conforms, yes or no" is right. Always say which one a result is about.

## The official texts

- [SHACL](https://www.w3.org/TR/2017/REC-shacl-20170720/), the standard. [Advanced Features](https://www.w3.org/TR/2017/NOTE-shacl-af-20170608/) and [JavaScript Extensions](https://www.w3.org/TR/2017/NOTE-shacl-js-20170608/), Notes
- Drafts of 1.2: [Core](https://www.w3.org/TR/2026/WD-shacl12-core-20261217/), [SPARQL](https://www.w3.org/TR/2026/WD-shacl12-sparql-20261119/), [Node Expressions](https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/), [Inference Rules](https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261218/), [Profiling](https://www.w3.org/TR/2026/WD-shacl12-profiling-20261215/), [User Interfaces](https://www.w3.org/TR/2026/WD-shacl12-ui-20261223/)

Next: [rules](rules.md).
