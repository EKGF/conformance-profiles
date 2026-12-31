---
title: Which standard do I need?
nav_order: 2
permalink: /choose/
description: From what you want to do to the standard that is made for it.
---

# Which standard do I need?

Most projects need two or three standards together, not one. Start with what you want to do.

## By task

| I want to | Look at | A first choice to consider |
| --- | --- | --- |
| Exchange facts between organizations | [RDF](families/rdf.md) | [`rdf11-turtle`](profiles/rdf/rdf11-turtle.md) for people, [`rdf11-n-triples`](profiles/rdf/rdf11-n-triples.md) for large files, [`json-ld11`](profiles/rdf/json-ld11.md) for web developers |
| Agree on words, with simple relations between them | [RDFS](families/rdfs.md) | [`rdfs11`](profiles/rdfs/rdfs11.md) |
| Define words precisely, and find contradictions | [OWL 2](families/owl.md) | One of the three smaller sizes: [`owl2-el`](profiles/owl/owl2-el.md), [`owl2-ql`](profiles/owl/owl2-ql.md), [`owl2-rl`](profiles/owl/owl2-rl.md) |
| Ask questions of RDF data | [SPARQL](families/sparql.md) | [`sparql11-query`](profiles/sparql/sparql11-query.md) |
| Reach a database for RDF over the Web | [SPARQL](families/sparql.md) | [`sparql11-protocol`](profiles/sparql/sparql11-protocol.md) |
| Validate data: is it complete and well formed? | [SHACL](families/shacl.md) | [`shacl10-core`](profiles/shacl/shacl10-core.md) |
| Transform data, for example into the words of another program | [SPARQL](families/sparql.md) | A `CONSTRUCT` query of [`sparql11-query`](profiles/sparql/sparql11-query.md) |
| Derive new facts with rules of my own | [Rules](families/rules.md) | Datalog is the common idea. For rules on RDF, [`sparql12-rl`](profiles/rules/sparql12-rl.md) is a draft |
| Make a list of terms, such as a thesaurus | [Shared vocabularies](families/vocabularies.md) | [`skos`](profiles/vocabularies/skos.md) |
| Publish a catalogue of datasets, or offer a data product | [Shared vocabularies](families/vocabularies.md) | [`dcat3`](profiles/vocabularies/dcat3.md), and [`dprod10`](profiles/vocabularies/dprod10.md), a beta version, for data products |
| Use the common words of finance: legal entities, control, loans | [Shared vocabularies](families/vocabularies.md#fibo-the-words-of-finance) | [`fibo-2026q3`](profiles/vocabularies/fibo-2026q3.md) for everything, or a part at OMG such as [`fibo-be11`](profiles/vocabularies/fibo-be11.md) |
| Say where data came from, or what others may do with it | [Shared vocabularies](families/vocabularies.md) | [`prov-o`](profiles/vocabularies/prov-o.md) and [`odrl22`](profiles/vocabularies/odrl22.md) |
| Search paths and patterns in a network with details on the connections | [Property graphs](families/property-graphs.md) | [`gql-2024`](profiles/property-graphs/gql-2024.md) or [`opencypher-9`](profiles/property-graphs/opencypher-9.md) |
| Search a graph that is stored in SQL tables | [Property graphs](families/property-graphs.md) | [`sql-pgq-2023`](profiles/property-graphs/sql-pgq-2023.md) |
| Replace a program, and get the same results | [Copies of products](families/products.md) | The profile of the version that you use now |

## Checking or concluding?

SHACL and OWL look alike, because both speak about classes and properties. They do different things with a gap in the data.

Suppose that every building with a mortgage on it must have a value, and the data has a building without one.

- **SHACL** says: *there is an error, the value is missing.*
- **OWL** says: *there is a value, and we don't know it yet.*

Use SHACL to validate data. Use OWL to define what words mean and to derive facts. Many projects use both.

## A standard, or something else?

| Kind | What it means for you | Examples |
| --- | --- | --- |
| Finished standard | The text hardly changes any more, apart from corrections. It has been reviewed widely | [`rdf11`](profiles/rdf/rdf11.md), [`owl2-dl`](profiles/owl/owl2-dl.md), [`sparql11-query`](profiles/sparql/sparql11-query.md), [`gql-2024`](profiles/property-graphs/gql-2024.md) |
| Draft of a standard | It can still change. Name the date of the text in every claim | [`rdf12`](profiles/rdf/rdf12.md), [`sparql12-query`](profiles/sparql/sparql12-query.md), [`shacl12-core`](profiles/shacl/shacl12-core.md) |
| Specification of a community | It is open and useful, but no standards body has accepted it | [`n3`](profiles/n3/n3.md), [`opencypher-9`](profiles/property-graphs/opencypher-9.md), [`gremlin-3.8`](profiles/property-graphs/gremlin-3.8.md) |
| Language of a product | One company decides about it | [`neo4j-cypher-25`](profiles/property-graphs/neo4j-cypher-25.md) |

## RDF or property graphs?

Neither is better. They were made for different work. [Two kinds of graphs](families/two-kinds-of-graphs.md) puts them side by side.

## Before you decide

1. Write down five real questions that your data must answer. Try them in the language.
2. Ask suppliers for [a claim that you can check](guide/read-a-claim.md), not for a list of names.
3. If a standard has parts, ask for each part. [`sparql11-query`](profiles/sparql/sparql11-query.md) says nothing about [`sparql11-update`](profiles/sparql/sparql11-update.md).
4. Look at the status. A draft may be the right choice, as long as you know that it is one.
