---
title: SPARQL
parent: The families
nav_order: 4
permalink: /families/sparql/
description: "SPARQL: asking questions of RDF data, changing it, and doing both over the Web."
---

# SPARQL

**SPARQL** is the language to ask questions of RDF data and to change it. It does for RDF what SQL does for tables.

## The problem

Facts are only useful if you can find them again: who owns a company that was founded before 2000? And a program should be able to ask that of any database for RDF, over the Web, without special code for each maker.

## An example

A question is called a **query**. It has a pattern with gaps. The names with a question mark are the gaps, called **variables**.

```sparql
PREFIX ex: <http://example.org/>

SELECT ?name ?year
WHERE {
  ?owner   ex:owns    ?company ;
           ex:name    ?name .
  ?company ex:founded ?year .
  FILTER (?year < 2000)
}
```

The answer is a table: one row, with *Harbour Property* and *1998*.

There are four forms of query:

| Form | You get |
| --- | --- |
| `SELECT` | A table |
| `ASK` | Yes or no |
| `CONSTRUCT` | New RDF, made from a pattern of yours |
| `DESCRIBE` | RDF about a thing. The product decides what is in it |

And this changes the data:

```sparql
PREFIX ex: <http://example.org/>
INSERT DATA { ex:harbour ex:owns ex:warehouse }
```

## A family of eleven

SPARQL is not one document. Each part has a job and a profile of its own. A product can have some and not others.

![Your program talks to a service with the protocol. The service offers query and update. A federated query goes on to another service. The results come back to your program in JSON, XML, CSV or TSV.](../diagrams/sparql-parts-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Your program talks to a service with the protocol. The service offers query and update. A federated query goes on to another service. The results come back to your program in JSON, XML, CSV or TSV.](../diagrams/sparql-parts-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Your program talks to a service with the protocol. The service offers query and update. A federated query goes on to another service. The results come back to your program in JSON, XML, CSV or TSV.](../diagrams/sparql-parts-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Your program talks to a service with the protocol. The service offers query and update. A federated query goes on to another service. The results come back to your program in JSON, XML, CSV or TSV.](../diagrams/sparql-parts-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

| Part | What it is for | Profiles: 1.1, and the draft 1.2 |
| --- | --- | --- |
| Query | Ask | [`sparql11-query`](../profiles/sparql/sparql11-query.md),<br>[`sparql12-query`](../profiles/sparql/sparql12-query.md),<br>[`sparql12-query-basic`](../profiles/sparql/sparql12-query-basic.md) |
| Update | Change | [`sparql11-update`](../profiles/sparql/sparql11-update.md),<br>[`sparql12-update`](../profiles/sparql/sparql12-update.md) |
| Results in JSON | Send a table as JSON | [`sparql11-results-json`](../profiles/sparql/sparql11-results-json.md),<br>[`sparql12-results-json`](../profiles/sparql/sparql12-results-json.md) |
| Results in XML | Send a table as XML | [`sparql11-results-xml`](../profiles/sparql/sparql11-results-xml.md),<br>[`sparql12-results-xml`](../profiles/sparql/sparql12-results-xml.md) |
| Results in CSV and TSV | Send a table to a spreadsheet | [`sparql11-results-csv-tsv`](../profiles/sparql/sparql11-results-csv-tsv.md),<br>[`sparql12-results-csv-tsv`](../profiles/sparql/sparql12-results-csv-tsv.md) |
| Protocol | Send a query or a change over the Web | [`sparql11-protocol`](../profiles/sparql/sparql11-protocol.md),<br>[`sparql12-protocol`](../profiles/sparql/sparql12-protocol.md) |
| Service Description | A service says what it can do | [`sparql11-service-description`](../profiles/sparql/sparql11-service-description.md),<br>[`sparql12-service-description`](../profiles/sparql/sparql12-service-description.md) |
| Federated Query | Ask another service from inside a query | [`sparql11-federated-query`](../profiles/sparql/sparql11-federated-query.md),<br>[`sparql12-federated-query`](../profiles/sparql/sparql12-federated-query.md) |
| Graph Store Protocol | Read or replace a whole graph over the Web | [`sparql11-graph-store-protocol`](../profiles/sparql/sparql11-graph-store-protocol.md),<br>[`sparql12-graph-store-protocol`](../profiles/sparql/sparql12-graph-store-protocol.md) |
| Entailment Regimes | Answers that use [what follows from the data](rdfs.md) | [`sparql11-entailment`](../profiles/sparql/sparql11-entailment.md),<br>[`sparql12-entailment`](../profiles/sparql/sparql12-entailment.md) |

The eleventh document of version 1.1 is an overview.

> [!WARNING]
> **SPARQL 1.2 RL** ([`sparql12-rl`](../profiles/rules/sparql12-rl.md)) is a language for rules. It has nothing to do with **OWL 2 RL** ([`owl2-rl`](../profiles/owl/owl2-rl.md)), although the names look alike. It is on the page about [rules](rules.md).

## The versions

| Version | Status and date | What changed |
| --- | --- | --- |
| SPARQL 1.0 ([`sparql10-query`](../profiles/sparql/sparql10-query.md)) | Standard, 15 January 2008 | Queries only |
| SPARQL 1.1 | **The standard**, 21 March 2013 | Changes to data, counting and sums, paths of any length, questions inside questions, "not", and the other parts in the table |
| SPARQL 1.2 | **Draft**. Query: Working Draft of 22 December 2026 | Facts about facts, direction of text, and a line that says the version |

SPARQL 1.2 goes with RDF 1.2. New in Query are:

- patterns for **triple terms**, and functions to make them and take them apart, such as `TRIPLE` and `SUBJECT`
- functions for the direction of a text, such as `LANGDIR`
- a line such as `VERSION "1.2"` at the start
- an exact definition of `EXISTS`, which 1.1 left partly open.

As with RDF, there is a **basic** level without triple terms. Every query of 1.1 is meant to be a query of 1.2 basic, and every query of basic is one of 1.2.

## The official tests

The tests are in [w3c/rdf-tests](https://github.com/w3c/rdf-tests), in folders per subject. A typical test has data, a query and the expected answer. Others only ask if a query is written correctly. For version 1.2 we counted 271 new tests on 28 December 2026, on top of those for 1.1.

Look at which parts were tested. The largest group is about Query. The parts that need a running service, such as the Protocol, have fewer tests, and are harder to run.

## The official texts

- [SPARQL 1.0](https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/)
- [SPARQL 1.1 Overview](https://www.w3.org/TR/2013/REC-sparql11-overview-20130321/): all parts with a short explanation
- [Query](https://www.w3.org/TR/2013/REC-sparql11-query-20130321/), [Update](https://www.w3.org/TR/2013/REC-sparql11-update-20130321/), [Protocol](https://www.w3.org/TR/2013/REC-sparql11-protocol-20130321/), [Entailment Regimes](https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/)
- Drafts of 1.2: [Query](https://www.w3.org/TR/2026/WD-sparql12-query-20261222/), [Update](https://www.w3.org/TR/2026/WD-sparql12-update-20261222/), [What's New](https://www.w3.org/TR/2026/DNOTE-sparql12-new-20260714/) (still very short)

Next: [how to check data with SHACL](shacl.md).
