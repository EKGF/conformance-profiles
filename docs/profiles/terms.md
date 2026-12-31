---
title: "Terms"
nav_exclude: true
noindex: true
permalink: /terms/
description: "The words of our own that describe the profiles."
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Terms

These are the words of our own in the data. The other words come from the [Profiles Vocabulary](https://www.w3.org/TR/dx-prof/), Dublin Core, SKOS and RDF Schema.

<a id="Product"></a>

## conf:Product

**Product** (Class). A program or library whose behaviour a compatibility profile describes.

`https://ekgf.org/conformance-profiles/terms#Product`

<a id="group"></a>

## conf:group

**group** (ObjectProperty). The part of the list that a profile belongs to.

`https://ekgf.org/conformance-profiles/terms#group`

<a id="position"></a>

## conf:position

**position** (DatatypeProperty). The place of a group in the list.

`https://ekgf.org/conformance-profiles/terms#position`

<a id="status"></a>

## conf:status

**status** (ObjectProperty). How far the specification of a profile has come.

`https://ekgf.org/conformance-profiles/terms#status`

<a id="closeTo"></a>

## conf:closeTo

**close to** (ObjectProperty). A profile that has much in common with this one, where neither is a profile of the other. Use it when prof:isProfileOf would say too much.

`https://ekgf.org/conformance-profiles/terms#closeTo`

<a id="stability"></a>

## conf:stability

**stability** (ObjectProperty). Whether the token of a profile can still change.

`https://ekgf.org/conformance-profiles/terms#stability`

<a id="options"></a>

## conf:options

**options** (ObjectProperty). A set of options that a claim for this profile can name. An option is a parameter of the claim, and not a profile.

`https://ekgf.org/conformance-profiles/terms#options`

<a id="OptionSet"></a>

## conf:OptionSet

**Option set** (Class). A set of options with names by a publisher. This list says where the names come from, and does not repeat them.

`https://ekgf.org/conformance-profiles/terms#OptionSet`

<a id="access"></a>

## conf:access

**access** (ObjectProperty). Whether anyone can read the text of a specification without paying.

`https://ekgf.org/conformance-profiles/terms#access`

<a id="publisherKind"></a>

## conf:publisherKind

**kind of publisher** (ObjectProperty). What sort of organization or group a publisher is.

`https://ekgf.org/conformance-profiles/terms#publisherKind`

<a id="product"></a>

## conf:product

**product** (ObjectProperty). The product whose behaviour a compatibility profile describes.

`https://ekgf.org/conformance-profiles/terms#product`

<a id="productVersion"></a>

## conf:productVersion

**product version** (DatatypeProperty). The version of that product. Another version can give other results, so it gets its own profile.

`https://ekgf.org/conformance-profiles/terms#productVersion`

<a id="variant"></a>

## conf:variant

**variant** (DatatypeProperty). The mode of the product, if it has more than one.

`https://ekgf.org/conformance-profiles/terms#variant`

<a id="statuses"></a>

## conf:statuses

**Statuses** (ConceptScheme). The values of conf:status.

`https://ekgf.org/conformance-profiles/terms#statuses`

<a id="international-standard"></a>

## conf:international-standard

**International Standard** (Concept). A finished standard of an international standards organization, such as ISO/IEC.

`https://ekgf.org/conformance-profiles/terms#international-standard`

<a id="recommendation"></a>

## conf:recommendation

**Recommendation** (Concept). A W3C Recommendation: a finished standard.

`https://ekgf.org/conformance-profiles/terms#recommendation`

<a id="candidate-recommendation"></a>

## conf:candidate-recommendation

**Candidate Recommendation** (Concept). A W3C Candidate Recommendation: complete, and waiting for implementations.

`https://ekgf.org/conformance-profiles/terms#candidate-recommendation`

<a id="candidate-recommendation-draft"></a>

## conf:candidate-recommendation-draft

**Candidate Recommendation Draft** (Concept). A W3C draft with changes to a Candidate Recommendation.

`https://ekgf.org/conformance-profiles/terms#candidate-recommendation-draft`

<a id="working-draft"></a>

## conf:working-draft

**Working Draft** (Concept). A W3C Working Draft. It can still change in every way.

`https://ekgf.org/conformance-profiles/terms#working-draft`

<a id="note"></a>

## conf:note

**Note** (Concept). A W3C Note. It is not a standard.

`https://ekgf.org/conformance-profiles/terms#note`

<a id="editors-draft"></a>

## conf:editors-draft

**Editor's Draft** (Concept). A text of the editors of a W3C Working Group. The group has not published it as its own.

`https://ekgf.org/conformance-profiles/terms#editors-draft`

<a id="dcmi-recommendation"></a>

## conf:dcmi-recommendation

**DCMI Recommendation** (Concept). A finished specification of the Dublin Core Metadata Initiative.

`https://ekgf.org/conformance-profiles/terms#dcmi-recommendation`

<a id="beta-specification"></a>

## conf:beta-specification

**Beta specification** (Concept). A specification of the OMG that is adopted but not final. Its number can still change, and so can its text.

`https://ekgf.org/conformance-profiles/terms#beta-specification`

<a id="formal-specification"></a>

## conf:formal-specification

**Formal specification** (Concept). A finished specification of the OMG.

`https://ekgf.org/conformance-profiles/terms#formal-specification`

<a id="community-group-report"></a>

## conf:community-group-report

**Community Group report** (Concept). A report of a W3C Community Group. It is not a standard and not on its way to become one.

`https://ekgf.org/conformance-profiles/terms#community-group-report`

<a id="community-specification"></a>

## conf:community-specification

**Community specification** (Concept). A specification that a community or a company publishes outside a standards organization.

`https://ekgf.org/conformance-profiles/terms#community-specification`

<a id="no-standard"></a>

## conf:no-standard

**no standard** (Concept). No standards body publishes this profile.

`https://ekgf.org/conformance-profiles/terms#no-standard`

<a id="product-language"></a>

## conf:product-language

**language of a product** (Concept). A company defines the language for its own product and documents it. It is not a standard.

`https://ekgf.org/conformance-profiles/terms#product-language`

<a id="product-format"></a>

## conf:product-format

**file format of a product** (Concept). A company defines the format for its own product and documents it. It is not a standard.

`https://ekgf.org/conformance-profiles/terms#product-format`

<a id="product-behaviour"></a>

## conf:product-behaviour

**behaviour of a product** (Concept). What one version of a product does.

`https://ekgf.org/conformance-profiles/terms#product-behaviour`

<a id="stabilities"></a>

## conf:stabilities

**Stabilities** (ConceptScheme). The values of conf:stability.

`https://ekgf.org/conformance-profiles/terms#stabilities`

<a id="stable"></a>

## conf:stable

**stable** (Concept). The token, its meaning and its address are settled. After a release they never change.

`https://ekgf.org/conformance-profiles/terms#stable`

<a id="draft"></a>

## conf:draft

**draft** (Concept). The token can still change or disappear, for example because the specification is a draft. It is not in a release.

`https://ekgf.org/conformance-profiles/terms#draft`

<a id="accesses"></a>

## conf:accesses

**Access** (ConceptScheme). The values of conf:access.

`https://ekgf.org/conformance-profiles/terms#accesses`

<a id="free"></a>

## conf:free

**free** (Concept). Anyone can read the text without paying.

`https://ekgf.org/conformance-profiles/terms#free`

<a id="paid"></a>

## conf:paid

**paid** (Concept). The official text is for sale.

`https://ekgf.org/conformance-profiles/terms#paid`

<a id="publisher-kinds"></a>

## conf:publisher-kinds

**Kinds of publishers** (ConceptScheme). The values of conf:publisherKind.

`https://ekgf.org/conformance-profiles/terms#publisher-kinds`

<a id="standards-organization"></a>

## conf:standards-organization

**standards organization** (Concept). An organization whose task is to make standards.

`https://ekgf.org/conformance-profiles/terms#standards-organization`

<a id="community"></a>

## conf:community

**community** (Concept). A group of people or organizations that works in public, without the task of a standards organization.

`https://ekgf.org/conformance-profiles/terms#community`

<a id="product-maker"></a>

## conf:product-maker

**product maker** (Concept). The people or the company behind a product.

`https://ekgf.org/conformance-profiles/terms#product-maker`

<a id="scientific-publisher"></a>

## conf:scientific-publisher

**scientific publisher** (Concept). A publisher of journals or books.

`https://ekgf.org/conformance-profiles/terms#scientific-publisher`

<a id="publisher-w3c"></a>

## conf:publisher-w3c

**W3C** (Agent). The World Wide Web Consortium: its working groups publish the standards for RDF, OWL, SPARQL and SHACL.

`https://ekgf.org/conformance-profiles/terms#publisher-w3c`

<a id="publisher-iso-iec"></a>

## conf:publisher-iso-iec

**ISO and IEC** (Agent). The International Organization for Standardization and the International Electrotechnical Commission. A joint committee makes GQL and SQL.

`https://ekgf.org/conformance-profiles/terms#publisher-iso-iec`

<a id="publisher-omg"></a>

## conf:publisher-omg

**OMG** (Agent). The Object Management Group. Its Enterprise Knowledge Graph Forum (EKGF) works on DPROD, and also makes this list.

`https://ekgf.org/conformance-profiles/terms#publisher-omg`

<a id="publisher-edm-council"></a>

## conf:publisher-edm-council

**EDM Council** (Agent). An association of companies, many of them banks, for the management of data. It makes FIBO, and publishes a new version each quarter.

`https://ekgf.org/conformance-profiles/terms#publisher-edm-council`

<a id="publisher-dcmi"></a>

## conf:publisher-dcmi

**DCMI** (Agent). The Dublin Core Metadata Initiative. It makes specifications for describing documents and data.

`https://ekgf.org/conformance-profiles/terms#publisher-dcmi`

<a id="publisher-rdf-dev-community-group"></a>

## conf:publisher-rdf-dev-community-group

**W3C RDF-DEV Community Group** (Agent). A group at the W3C where anyone can take part. Its reports are not standards of the W3C.

`https://ekgf.org/conformance-profiles/terms#publisher-rdf-dev-community-group`

<a id="publisher-opencypher"></a>

## conf:publisher-opencypher

**openCypher project** (Agent). An open project for the Cypher language. Neo4j owns the name Cypher.

`https://ekgf.org/conformance-profiles/terms#publisher-opencypher`

<a id="publisher-tinkerpop"></a>

## conf:publisher-tinkerpop

**Apache TinkerPop** (Agent). The project of the Apache Software Foundation behind Gremlin.

`https://ekgf.org/conformance-profiles/terms#publisher-tinkerpop`

<a id="publisher-graphml"></a>

## conf:publisher-graphml

**GraphML working group** (Agent). A group from the graph drawing community.

`https://ekgf.org/conformance-profiles/terms#publisher-graphml`

<a id="publisher-pg-format"></a>

## conf:publisher-pg-format

**PG Format project** (Agent). The authors of PG Format, PG-JSON and PG-JSONL.

`https://ekgf.org/conformance-profiles/terms#publisher-pg-format`

<a id="publisher-yars-pg"></a>

## conf:publisher-yars-pg

**YARS-PG project** (Agent). The authors of YARS-PG.

`https://ekgf.org/conformance-profiles/terms#publisher-yars-pg`

<a id="publisher-json-graph"></a>

## conf:publisher-json-graph

**JSON Graph Format project** (Agent). The authors of JSON Graph Format.

`https://ekgf.org/conformance-profiles/terms#publisher-json-graph`

<a id="publisher-neo4j"></a>

## conf:publisher-neo4j

**Neo4j** (Agent). The company behind the Neo4j database.

`https://ekgf.org/conformance-profiles/terms#publisher-neo4j`

<a id="publisher-oracle"></a>

## conf:publisher-oracle

**Oracle** (Agent). The company behind PGQL.

`https://ekgf.org/conformance-profiles/terms#publisher-oracle`

<a id="publisher-tigergraph"></a>

## conf:publisher-tigergraph

**TigerGraph** (Agent). The company behind the TigerGraph database.

`https://ekgf.org/conformance-profiles/terms#publisher-tigergraph`

<a id="publisher-amazon"></a>

## conf:publisher-amazon

**Amazon Web Services** (Agent). The company behind Amazon Neptune.

`https://ekgf.org/conformance-profiles/terms#publisher-amazon`

<a id="publisher-n3-community-group"></a>

## conf:publisher-n3-community-group

**W3C N3 Community Group** (Agent). A group at the W3C where anyone can take part. Its reports are not standards of the W3C.

`https://ekgf.org/conformance-profiles/terms#publisher-n3-community-group`

<a id="publisher-shacl-community-group"></a>

## conf:publisher-shacl-community-group

**W3C SHACL Community Group** (Agent). A group at the W3C where anyone can take part. Its reports are not standards of the W3C.

`https://ekgf.org/conformance-profiles/terms#publisher-shacl-community-group`

<a id="publisher-rdflib"></a>

## conf:publisher-rdflib

**RDFLib project** (Agent). The people behind rdflib, owlrl and pySHACL.

`https://ekgf.org/conformance-profiles/terms#publisher-rdflib`

<a id="publisher-oxford-semantic"></a>

## conf:publisher-oxford-semantic

**Oxford Semantic Technologies** (Agent). The company behind RDFox.

`https://ekgf.org/conformance-profiles/terms#publisher-oxford-semantic`

<a id="publisher-elsevier"></a>

## conf:publisher-elsevier

**Elsevier** (Agent). The publisher of the Journal of Web Semantics.

`https://ekgf.org/conformance-profiles/terms#publisher-elsevier`

<a id="options-recognized-datatypes"></a>

## conf:options-recognized-datatypes

**recognized datatypes** (OptionSet). The datatypes that a reasoner recognizes. Each has an IRI as its name.

`https://ekgf.org/conformance-profiles/terms#options-recognized-datatypes`

<a id="options-gql-features"></a>

## conf:options-gql-features

**optional features of GQL** (OptionSet). The optional features of GQL. The standard gives each a code of four characters.

`https://ekgf.org/conformance-profiles/terms#options-gql-features`

<a id="options-gremlin-features"></a>

## conf:options-gremlin-features

**features of a graph in Gremlin** (OptionSet). What a graph can do, such as several values for one property. The test suite marks its scenarios with them.

`https://ekgf.org/conformance-profiles/terms#options-gremlin-features`

<a id="product-owlrl"></a>

## conf:product-owlrl

**owlrl** (Product). A Python package that adds the results of RDFS and OWL 2 RL rules to an rdflib graph.

`https://ekgf.org/conformance-profiles/terms#product-owlrl`

<a id="product-pyshacl"></a>

## conf:product-pyshacl

**pySHACL** (Product). A SHACL validator in Python.

`https://ekgf.org/conformance-profiles/terms#product-pyshacl`

<a id="product-rdflib"></a>

## conf:product-rdflib

**rdflib** (Product). A Python library for RDF, with a SPARQL engine.

`https://ekgf.org/conformance-profiles/terms#product-rdflib`

<a id="product-rdfox"></a>

## conf:product-rdfox

**RDFox** (Product). A store for RDF with a Datalog rule engine.

`https://ekgf.org/conformance-profiles/terms#product-rdfox`

<a id="families"></a>

## conf:families

**Families** (ConceptScheme). The families of standards and languages, in the order of the guide. Each group of profiles is in one of them.

`https://ekgf.org/conformance-profiles/terms#families`

<a id="family-rdf"></a>

## conf:family-rdf

**RDF and its formats** (Concept). Facts in three parts, and the file formats that carry them.

`https://ekgf.org/conformance-profiles/terms#family-rdf`

<a id="family-rdfs"></a>

## conf:family-rdfs

**RDFS and what follows** (Concept). Simple vocabularies, and new facts that follow from them.

`https://ekgf.org/conformance-profiles/terms#family-rdfs`

<a id="family-owl"></a>

## conf:family-owl

**OWL 2** (Concept). Precise vocabularies, in several sizes.

`https://ekgf.org/conformance-profiles/terms#family-owl`

<a id="family-sparql"></a>

## conf:family-sparql

**SPARQL** (Concept). Questions, changes, and the way to send them over the Web.

`https://ekgf.org/conformance-profiles/terms#family-sparql`

<a id="family-shacl"></a>

## conf:family-shacl

**SHACL** (Concept). Shapes that data must have.

`https://ekgf.org/conformance-profiles/terms#family-shacl`

<a id="family-rules"></a>

## conf:family-rules

**Rules and Datalog** (Concept). "If this, then that", from simple rules to calculations.

`https://ekgf.org/conformance-profiles/terms#family-rules`

<a id="family-n3"></a>

## conf:family-n3

**Notation3 (N3)** (Concept). Data and rules in one text.

`https://ekgf.org/conformance-profiles/terms#family-n3`

<a id="family-vocabularies"></a>

## conf:family-vocabularies

**Shared vocabularies** (Concept). Ready-made words to share with others: terms, datasets, origin, permission, test results, finance.

`https://ekgf.org/conformance-profiles/terms#family-vocabularies`

<a id="family-property-graphs"></a>

## conf:family-property-graphs

**Property graphs** (Concept). Things and connections, both with details.

`https://ekgf.org/conformance-profiles/terms#family-property-graphs`

<a id="family-products"></a>

## conf:family-products

**Copies of products** (Concept). The behaviour of one version of one program.

`https://ekgf.org/conformance-profiles/terms#family-products`

<a id="groups"></a>

## conf:groups

**Groups** (ConceptScheme). The values of conf:group.

`https://ekgf.org/conformance-profiles/terms#groups`

<a id="group-rdf"></a>

## conf:group-rdf

**RDF data model** (Concept). Graphs and datasets: which kinds of statements can be in the data.

`https://ekgf.org/conformance-profiles/terms#group-rdf`

<a id="group-entailment"></a>

## conf:group-entailment

**RDFS and entailment** (Concept). What follows from an RDF graph, with and without the RDF Schema vocabulary, and which datatypes a reasoner recognizes.

`https://ekgf.org/conformance-profiles/terms#group-entailment`

<a id="group-owl-language"></a>

## conf:group-owl-language

**OWL 2 language** (Concept). Which OWL 2 ontologies are allowed.

`https://ekgf.org/conformance-profiles/terms#group-owl-language`

<a id="group-owl-semantics"></a>

## conf:group-owl-semantics

**OWL 2 semantics** (Concept). What follows from an OWL ontology.

`https://ekgf.org/conformance-profiles/terms#group-owl-semantics`

<a id="group-sparql-query"></a>

## conf:group-sparql-query

**SPARQL query and update** (Concept). Questions to RDF data and changes to it, also across several services and with entailment.

`https://ekgf.org/conformance-profiles/terms#group-sparql-query`

<a id="group-sparql-results"></a>

## conf:group-sparql-results

**SPARQL result formats** (Concept). Text formats for the answers to queries.

`https://ekgf.org/conformance-profiles/terms#group-sparql-results`

<a id="group-sparql-protocols"></a>

## conf:group-sparql-protocols

**SPARQL protocols and services** (Concept). How to send queries, updates and whole graphs over the Web, and how a service describes itself.

`https://ekgf.org/conformance-profiles/terms#group-sparql-protocols`

<a id="group-shacl"></a>

## conf:group-shacl

**SHACL** (Concept). Validation with SHACL 1.0 of 2017 and its extensions, and the parts of SHACL 1.2.

`https://ekgf.org/conformance-profiles/terms#group-shacl`

<a id="group-rules"></a>

## conf:group-rules

**W3C rule languages** (Concept). RIF and SPARQL 1.2 RL.

`https://ekgf.org/conformance-profiles/terms#group-rules`

<a id="group-datalog"></a>

## conf:group-datalog

**Datalog** (Concept). Levels of Datalog, by what a rule can contain.

`https://ekgf.org/conformance-profiles/terms#group-datalog`

<a id="group-n3"></a>

## conf:group-n3

**Notation3** (Concept). The rule language Notation3 and its built-in functions.

`https://ekgf.org/conformance-profiles/terms#group-n3`

<a id="group-rdf-syntax"></a>

## conf:group-rdf-syntax

**RDF serialization formats** (Concept). Text formats for RDF graphs and datasets.

`https://ekgf.org/conformance-profiles/terms#group-rdf-syntax`

<a id="group-owl-syntax"></a>

## conf:group-owl-syntax

**OWL 2 syntaxes** (Concept). Text formats for OWL 2 ontologies.

`https://ekgf.org/conformance-profiles/terms#group-owl-syntax`

<a id="group-lpg-standards"></a>

## conf:group-lpg-standards

**Property graphs: standards** (Concept). Query languages for property graphs that ISO and IEC publish.

`https://ekgf.org/conformance-profiles/terms#group-lpg-standards`

<a id="group-lpg-community"></a>

## conf:group-lpg-community

**Property graphs: languages of a community** (Concept). Query languages for property graphs that a community publishes. They are not standards.

`https://ekgf.org/conformance-profiles/terms#group-lpg-community`

<a id="group-lpg-formats"></a>

## conf:group-lpg-formats

**Property graphs: formats of a community** (Concept). Text and binary formats for graphs that a community publishes. They are not standards.

`https://ekgf.org/conformance-profiles/terms#group-lpg-formats`

<a id="group-lpg-products"></a>

## conf:group-lpg-products

**Property graphs: languages and formats of a product** (Concept). What one company defines for its own product, and documents as such. They are not standards.

`https://ekgf.org/conformance-profiles/terms#group-lpg-products`

<a id="group-compatibility"></a>

## conf:group-compatibility

**Compatibility profiles** (Concept). What one version of a product does.

`https://ekgf.org/conformance-profiles/terms#group-compatibility`

<a id="group-skos"></a>

## conf:group-skos

**SKOS** (Concept). Lists of terms, such as a thesaurus or a classification.

`https://ekgf.org/conformance-profiles/terms#group-skos`

<a id="group-dcmi"></a>

## conf:group-dcmi

**DCMI Metadata Terms** (Concept). Words to describe anything: the Dublin Core.

`https://ekgf.org/conformance-profiles/terms#group-dcmi`

<a id="group-datasets-and-profiles"></a>

## conf:group-datasets-and-profiles

**Datasets and profiles** (Concept). Catalogues of datasets, and profiles of standards.

`https://ekgf.org/conformance-profiles/terms#group-datasets-and-profiles`

<a id="group-dprod"></a>

## conf:group-dprod

**OMG Data Product Ontology (DPROD)** (Concept). Data products: their owner, purpose, status and data.

`https://ekgf.org/conformance-profiles/terms#group-dprod`

<a id="group-provenance"></a>

## conf:group-provenance

**Provenance** (Concept). Where something came from: who made it, when and how.

`https://ekgf.org/conformance-profiles/terms#group-provenance`

<a id="group-policies"></a>

## conf:group-policies

**Policies** (Concept). What may, must not and must be done with something.

`https://ekgf.org/conformance-profiles/terms#group-policies`

<a id="group-test-results"></a>

## conf:group-test-results

**Test results** (Concept). Who tested what, and the outcome.

`https://ekgf.org/conformance-profiles/terms#group-test-results`

<a id="group-fibo"></a>

## conf:group-fibo

**Financial Industry Business Ontology (FIBO)** (Concept). Words for finance: companies, contracts, products and markets.

`https://ekgf.org/conformance-profiles/terms#group-fibo`

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
