---
title: "All profiles"
nav_order: 5
permalink: /profiles/
description: "Names for the parts and versions of standards and languages for graphs that a product can be tested against: RDF, OWL, SPARQL, SHACL, rules, shared vocabularies and property graphs."
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# All profiles

Names for the parts and versions of standards and languages for graphs that a product can be tested against: RDF, OWL, SPARQL, SHACL, rules, shared vocabularies and property graphs.

A program uses the token. The tables say whose specification it is, how far that has come, and whether the token can still change (draft) or not (stable). The page of a profile has its address and all other facts.

## RDF and its formats

Facts in three parts, and the file formats that carry them. More on the page [RDF and its formats](../families/rdf.md).

### RDF data model

Graphs and datasets: which kinds of statements can be in the data.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [RDF 1.1](rdf/rdf11.md) `rdf11` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 Basic](rdf/rdf12-basic.md) `rdf12-basic` | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 Full](rdf/rdf12.md) `rdf12` | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDF-star and SPARQL-star](rdf/rdf-star-2021.md) `rdf-star-2021` | [Community Group report](../terms.md#community-group-report) | [draft](../terms.md#draft) | [W3C RDF-DEV Community Group](../terms.md#publisher-rdf-dev-community-group) |

### RDF syntaxes

Text formats for RDF graphs and datasets.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [RDF 1.1 Turtle](rdf/rdf11-turtle.md) `rdf11-turtle` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 Turtle](rdf/rdf12-turtle.md) `rdf12-turtle` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.1 TriG](rdf/rdf11-trig.md) `rdf11-trig` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 TriG](rdf/rdf12-trig.md) `rdf12-trig` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.1 N-Triples](rdf/rdf11-n-triples.md) `rdf11-n-triples` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 N-Triples](rdf/rdf12-n-triples.md) `rdf12-n-triples` | [Candidate Recommendation](../terms.md#candidate-recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.1 N-Quads](rdf/rdf11-n-quads.md) `rdf11-n-quads` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 N-Quads](rdf/rdf12-n-quads.md) `rdf12-n-quads` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.1 RDF/XML](rdf/rdf11-xml.md) `rdf11-xml` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 RDF/XML](rdf/rdf12-xml.md) `rdf12-xml` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [JSON-LD 1.1](rdf/json-ld11.md) `json-ld11` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [JSON-LD 1.1 API](rdf/json-ld11-api.md) `json-ld11-api` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |

## RDFS and what follows

Simple vocabularies, and new facts that follow from them. More on the page [RDFS and what follows](../families/rdfs.md).

### RDF and RDFS entailment

What follows from an RDF graph, with and without the RDF Schema vocabulary.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [Simple entailment (any version)](rdfs/simple-entailment.md) `simple-entailment` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF entailment (any version)](rdfs/rdf-entailment.md) `rdf-entailment` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDFS entailment (any version)](rdfs/rdfs.md) `rdfs` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [Datatype entailment (any version)](rdfs/d-entailment.md) `d-entailment` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.1 simple entailment](rdfs/rdf11-simple-entailment.md) `rdf11-simple-entailment` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.1 RDF entailment](rdfs/rdf11-rdf-entailment.md) `rdf11-rdf-entailment` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDFS 1.1](rdfs/rdfs11.md) `rdfs11` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 simple entailment](rdfs/rdf12-simple-entailment.md) `rdf12-simple-entailment` | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDF 1.2 RDF entailment](rdfs/rdf12-rdf-entailment.md) `rdf12-rdf-entailment` | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDFS 1.2](rdfs/rdfs12.md) `rdfs12` | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [RDFS-Plus](rdfs/rdfs-plus.md) `rdfs-plus` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |

### Sets of recognized datatypes

Which datatypes a reasoner recognizes.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [Datatypes that RDF 1.1 requires](rdfs/datatypes-rdf11.md) `datatypes-rdf11` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [Datatypes that RDF 1.2 requires](rdfs/datatypes-rdf12.md) `datatypes-rdf12` | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [Datatypes of OWL 2 RL](rdfs/datatypes-owl2-rl.md) `datatypes-owl2-rl` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |

## OWL 2

Precise vocabularies, in several sizes. More on the page [OWL 2](../families/owl.md).

### OWL 2 language

Which OWL 2 ontologies are allowed.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [OWL 2 Full](owl/owl2-full.md) `owl2-full` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 DL](owl/owl2-dl.md) `owl2-dl` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 EL](owl/owl2-el.md) `owl2-el` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 QL](owl/owl2-ql.md) `owl2-ql` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 RL](owl/owl2-rl.md) `owl2-rl` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |

### OWL semantics and rules

What follows from an OWL ontology.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [OWL 2 Direct Semantics](owl/owl2-direct-semantics.md) `owl2-direct-semantics` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 RDF-Based Semantics](owl/owl2-rdf-based-semantics.md) `owl2-rdf-based-semantics` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 RL/RDF rules](owl/owl2-rl-rdf-rules.md) `owl2-rl-rdf-rules` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 RL/RDF rules with RDFS](owl/owl2-rl-rdf-rules-rdfs.md) `owl2-rl-rdf-rules-rdfs` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [pD\* (ter Horst)](owl/pd-star.md) `pd-star` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) | [Elsevier](../terms.md#publisher-elsevier) |

### OWL syntaxes

Text formats for OWL 2 ontologies.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [OWL 2 Functional-Style Syntax](owl/owl2-functional.md) `owl2-functional` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 XML Serialization (OWL/XML)](owl/owl2-xml.md) `owl2-xml` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 Manchester Syntax](owl/owl2-manchester.md) `owl2-manchester` | [Note](../terms.md#note) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [OWL 2 Mapping to RDF Graphs](owl/owl2-rdf-mapping.md) `owl2-rdf-mapping` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |

## SPARQL

Questions, changes, and the way to send them over the Web. More on the page [SPARQL](../families/sparql.md).

### SPARQL 1.0 and 1.1

Queries of SPARQL 1.0, and queries, updates, protocols and result formats of SPARQL 1.1.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [SPARQL 1.0 Query](sparql/sparql10-query.md) `sparql10-query` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 Query](sparql/sparql11-query.md) `sparql11-query` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 Update](sparql/sparql11-update.md) `sparql11-update` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 results in JSON](sparql/sparql11-results-json.md) `sparql11-results-json` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 results in CSV and TSV](sparql/sparql11-results-csv-tsv.md) `sparql11-results-csv-tsv` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 results in XML](sparql/sparql11-results-xml.md) `sparql11-results-xml` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 Protocol](sparql/sparql11-protocol.md) `sparql11-protocol` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 Service Description](sparql/sparql11-service-description.md) `sparql11-service-description` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 Federated Query](sparql/sparql11-federated-query.md) `sparql11-federated-query` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 Graph Store HTTP Protocol](sparql/sparql11-graph-store-protocol.md) `sparql11-graph-store-protocol` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.1 Entailment Regimes](sparql/sparql11-entailment.md) `sparql11-entailment` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |

### SPARQL 1.2

Queries, updates, rules, protocols and result formats of SPARQL 1.2.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [SPARQL 1.2 Query](sparql/sparql12-query.md) `sparql12-query` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 Query, basic](sparql/sparql12-query-basic.md) `sparql12-query-basic` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 Update](sparql/sparql12-update.md) `sparql12-update` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 results in JSON](sparql/sparql12-results-json.md) `sparql12-results-json` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 results in CSV and TSV](sparql/sparql12-results-csv-tsv.md) `sparql12-results-csv-tsv` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 results in XML](sparql/sparql12-results-xml.md) `sparql12-results-xml` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 Protocol](sparql/sparql12-protocol.md) `sparql12-protocol` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 Service Description](sparql/sparql12-service-description.md) `sparql12-service-description` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 Federated Query](sparql/sparql12-federated-query.md) `sparql12-federated-query` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 Graph Store Protocol](sparql/sparql12-graph-store-protocol.md) `sparql12-graph-store-protocol` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 Entailment Regimes](sparql/sparql12-entailment.md) `sparql12-entailment` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |

## SHACL

Shapes that data must have. More on the page [SHACL](../families/shacl.md).

### SHACL 1.0

Validation with SHACL of 2017 and its extensions.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [SHACL 1.0 Core](shacl/shacl10-core.md) `shacl10-core` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.0 SPARQL](shacl/shacl10-sparql.md) `shacl10-sparql` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SHACL Advanced Features](shacl/shacl10-af.md) `shacl10-af` | [Note](../terms.md#note) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SHACL JavaScript Extensions](shacl/shacl10-js.md) `shacl10-js` | [Note](../terms.md#note) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SHACL Compact Syntax](shacl/shacl10-compact-syntax.md) `shacl10-compact-syntax` | [Community Group report](../terms.md#community-group-report) | [draft](../terms.md#draft) | [W3C SHACL Community Group](../terms.md#publisher-shacl-community-group) |

### SHACL 1.2

The parts of SHACL 1.2.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [SHACL 1.2 Core](shacl/shacl12-core.md) `shacl12-core` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 SPARQL-Related Features](shacl/shacl12-sparql.md) `shacl12-sparql` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 SPARQL, validation](shacl/shacl12-sparql-validation.md) `shacl12-sparql-validation` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 SPARQL, node expressions](shacl/shacl12-sparql-node-expr.md) `shacl12-sparql-node-expr` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 SPARQL, custom functions](shacl/shacl12-sparql-functions.md) `shacl12-sparql-functions` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 Node Expressions](shacl/shacl12-node-expr.md) `shacl12-node-expr` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 Inference Rules](shacl/shacl12-inference-rules.md) `shacl12-inference-rules` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 Profiling](shacl/shacl12-profiling.md) `shacl12-profiling` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 User Interfaces](shacl/shacl12-ui.md) `shacl12-ui` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2 Compact Syntax](shacl/shacl12-compact-syntax.md) `shacl12-compact-syntax` | [Editor's Draft](../terms.md#editors-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SHACL 1.2, all parts](shacl/shacl12-union.md) `shacl12-union` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) |  |

## Rules and Datalog

"If this, then that", from simple rules to calculations. More on the page [Rules and Datalog](../families/rules.md).

### RIF and SPARQL 1.2 RL

Rule languages of the W3C.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [RIF Core](rules/rif-core.md) `rif-core` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [RIF Core entailment in SPARQL](rules/rif-core-entailment.md) `rif-core-entailment` | [Recommendation](../terms.md#recommendation) | [stable](../terms.md#stable) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 RL](rules/sparql12-rl.md) `sparql12-rl` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 RL, well-formed](rules/sparql12-rl-well-formed.md) `sparql12-rl-well-formed` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [SPARQL 1.2 RL, stratified](rules/sparql12-rl-stratified.md) `sparql12-rl-stratified` | [Working Draft](../terms.md#working-draft) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |

### Datalog

Levels of Datalog, by what a rule can contain.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [Datalog without recursion](rules/datalog-nonrecursive.md) `datalog-nonrecursive` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Positive Datalog](rules/datalog-positive.md) `datalog-positive` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Datalog with stratified negation](rules/datalog-stratified.md) `datalog-stratified` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Datalog with stratified aggregates](rules/datalog-stratified-aggregates.md) `datalog-stratified-aggregates` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Datalog built-ins](rules/datalog-built-ins.md) `datalog-built-ins` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Datalog with named graphs](rules/datalog-named-graphs.md) `datalog-named-graphs` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Datalog with predicates of any arity](rules/datalog-n-ary.md) `datalog-n-ary` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Datalog with Skolem terms](rules/datalog-skolem-terms.md) `datalog-skolem-terms` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Datalog with equality](rules/datalog-equality.md) `datalog-equality` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |
| [Classic syntax for Datalog](rules/datalog-classic-syntax.md) `datalog-classic-syntax` | [no standard](../terms.md#no-standard) | [draft](../terms.md#draft) |  |

## Notation3 (N3)

Data and rules in one text. More on the page [Notation3 (N3)](../families/n3.md).

### Notation3

The rule language Notation3 and its built-in functions.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [Notation3](n3/n3.md) `n3` | [Community Group report](../terms.md#community-group-report) | [draft](../terms.md#draft) | [W3C N3 Community Group](../terms.md#publisher-n3-community-group) |
| [Notation3 built-in functions](n3/n3-builtins.md) `n3-builtins` | [Community Group report](../terms.md#community-group-report) | [draft](../terms.md#draft) | [W3C N3 Community Group](../terms.md#publisher-n3-community-group) |

## Shared vocabularies

Ready-made words to share with others: terms, datasets, origin, permission, test results, finance. More on the page [Shared vocabularies](../families/vocabularies.md).

### Vocabularies

Vocabularies for RDF data that many organizations share. A claim is about data that uses the words, or about a product that makes, reads or checks such data.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [SKOS](vocabularies/skos.md) `skos` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [DCMI Metadata Terms](vocabularies/dcmi-terms-2020.md) `dcmi-terms-2020` | [DCMI Recommendation](../terms.md#dcmi-recommendation) | [draft](../terms.md#draft) | [DCMI](../terms.md#publisher-dcmi) |
| [DCAT 2](vocabularies/dcat2.md) `dcat2` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [DCAT 3](vocabularies/dcat3.md) `dcat3` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [DPROD 1.0](vocabularies/dprod10.md) `dprod10` | [Beta specification](../terms.md#beta-specification) | [draft](../terms.md#draft) | [OMG](../terms.md#publisher-omg) |
| [PROV-O](vocabularies/prov-o.md) `prov-o` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [PROV-CONSTRAINTS](vocabularies/prov-constraints.md) `prov-constraints` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [ODRL 2.2 Core](vocabularies/odrl22-core.md) `odrl22-core` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [ODRL 2.2](vocabularies/odrl22.md) `odrl22` | [Recommendation](../terms.md#recommendation) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [PROF](vocabularies/prof.md) `prof` | [Note](../terms.md#note) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [EARL 1.0](vocabularies/earl10.md) `earl10` | [Note](../terms.md#note) | [draft](../terms.md#draft) | [W3C](../terms.md#publisher-w3c) |
| [FIBO Foundations 1.2](vocabularies/fibo-fnd12.md) `fibo-fnd12` | [Formal specification](../terms.md#formal-specification) | [draft](../terms.md#draft) | [OMG](../terms.md#publisher-omg) |
| [FIBO Business Entities 1.1](vocabularies/fibo-be11.md) `fibo-be11` | [Formal specification](../terms.md#formal-specification) | [draft](../terms.md#draft) | [OMG](../terms.md#publisher-omg) |
| [FIBO Financial Business and Commerce 1.0](vocabularies/fibo-fbc10.md) `fibo-fbc10` | [Formal specification](../terms.md#formal-specification) | [draft](../terms.md#draft) | [OMG](../terms.md#publisher-omg) |
| [FIBO Indices and Indicators 1.0](vocabularies/fibo-ind10.md) `fibo-ind10` | [Formal specification](../terms.md#formal-specification) | [draft](../terms.md#draft) | [OMG](../terms.md#publisher-omg) |
| [FIBO, third quarter of 2026](vocabularies/fibo-2026q3.md) `fibo-2026q3` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [EDM Council](../terms.md#publisher-edm-council) |

## Property graphs

Things and connections, both with details. More on the page [Property graphs](../families/property-graphs.md).

### Property graphs: standards

Query languages for property graphs that ISO and IEC publish.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [GQL (ISO/IEC 39075:2024)](property-graphs/gql-2024.md) `gql-2024` | [International Standard](../terms.md#international-standard) | [stable](../terms.md#stable) | [ISO and IEC](../terms.md#publisher-iso-iec) |
| [GQL 2024, minimum conformance](property-graphs/gql-2024-minimum.md) `gql-2024-minimum` | [International Standard](../terms.md#international-standard) | [stable](../terms.md#stable) | [ISO and IEC](../terms.md#publisher-iso-iec) |
| [SQL/PGQ (ISO/IEC 9075-16:2023)](property-graphs/sql-pgq-2023.md) `sql-pgq-2023` | [International Standard](../terms.md#international-standard) | [stable](../terms.md#stable) | [ISO and IEC](../terms.md#publisher-iso-iec) |

### Property graphs: languages of a community

Query languages for property graphs that a community publishes. They are not standards.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [openCypher 9](property-graphs/opencypher-9.md) `opencypher-9` | [Community specification](../terms.md#community-specification) | [stable](../terms.md#stable) | [openCypher project](../terms.md#publisher-opencypher) |
| [openCypher 2024.3](property-graphs/opencypher-2024.3.md) `opencypher-2024.3` | [Community specification](../terms.md#community-specification) | [stable](../terms.md#stable) | [openCypher project](../terms.md#publisher-opencypher) |
| [Gremlin 3.7](property-graphs/gremlin-3.7.md) `gremlin-3.7` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [Gremlin 3.8](property-graphs/gremlin-3.8.md) `gremlin-3.8` | [Community specification](../terms.md#community-specification) | [stable](../terms.md#stable) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [Gremlin 4.0 (beta)](property-graphs/gremlin-4.0.md) `gremlin-4.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |

### Property graphs: formats of a community

Text and binary formats for graphs that a community publishes. They are not standards.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [GraphML](property-graphs/graphml-1.1.md) `graphml-1.1` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [GraphML working group](../terms.md#publisher-graphml) |
| [GraphSON 1.0](property-graphs/graphson-1.0.md) `graphson-1.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [GraphSON 2.0](property-graphs/graphson-2.0.md) `graphson-2.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [GraphSON 3.0](property-graphs/graphson-3.0.md) `graphson-3.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [GraphSON 4.0 (beta)](property-graphs/graphson-4.0.md) `graphson-4.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [GraphBinary 1.0](property-graphs/graphbinary-1.0.md) `graphbinary-1.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [GraphBinary 4.0 (beta)](property-graphs/graphbinary-4.0.md) `graphbinary-4.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [Apache TinkerPop](../terms.md#publisher-tinkerpop) |
| [PG Format 1.0](property-graphs/pg-format-1.0.md) `pg-format-1.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [PG Format project](../terms.md#publisher-pg-format) |
| [PG-JSON 1.0](property-graphs/pg-json-1.0.md) `pg-json-1.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [PG Format project](../terms.md#publisher-pg-format) |
| [PG-JSONL 1.0](property-graphs/pg-jsonl-1.0.md) `pg-jsonl-1.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [PG Format project](../terms.md#publisher-pg-format) |
| [YARS-PG 5.0](property-graphs/yars-pg-5.0.md) `yars-pg-5.0` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [YARS-PG project](../terms.md#publisher-yars-pg) |
| [JSON Graph Format 2](property-graphs/jgf-2.md) `jgf-2` | [Community specification](../terms.md#community-specification) | [draft](../terms.md#draft) | [JSON Graph Format project](../terms.md#publisher-json-graph) |

### Property graphs: languages and formats of a product

What one company defines for its own product, and documents as such. They are not standards.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [Cypher 5 (Neo4j)](property-graphs/neo4j-cypher-5.md) `neo4j-cypher-5` | [language of a product](../terms.md#product-language) | [draft](../terms.md#draft) | [Neo4j](../terms.md#publisher-neo4j) |
| [Cypher 25 (Neo4j)](property-graphs/neo4j-cypher-25.md) `neo4j-cypher-25` | [language of a product](../terms.md#product-language) | [draft](../terms.md#draft) | [Neo4j](../terms.md#publisher-neo4j) |
| [PGQL 2.1 (Oracle)](property-graphs/pgql-2.1.md) `pgql-2.1` | [language of a product](../terms.md#product-language) | [draft](../terms.md#draft) | [Oracle](../terms.md#publisher-oracle) |
| [GSQL 4.3 (TigerGraph)](property-graphs/gsql-4.3.md) `gsql-4.3` | [language of a product](../terms.md#product-language) | [draft](../terms.md#draft) | [TigerGraph](../terms.md#publisher-tigergraph) |
| [CSV for neo4j-admin import](property-graphs/neo4j-import-csv.md) `neo4j-import-csv` | [file format of a product](../terms.md#product-format) | [draft](../terms.md#draft) | [Neo4j](../terms.md#publisher-neo4j) |
| [openCypher CSV of Amazon Neptune](property-graphs/neptune-opencypher-csv.md) `neptune-opencypher-csv` | [file format of a product](../terms.md#product-format) | [draft](../terms.md#draft) | [Amazon Web Services](../terms.md#publisher-amazon) |
| [Gremlin CSV of Amazon Neptune](property-graphs/neptune-gremlin-csv.md) `neptune-gremlin-csv` | [file format of a product](../terms.md#product-format) | [draft](../terms.md#draft) | [Amazon Web Services](../terms.md#publisher-amazon) |

## Copies of products

The behaviour of one version of one program. More on the page [Copies of products](../families/products.md).

### Compatibility profiles

What one version of a product does.

| Profile and token | Status | Token is | Publisher |
| --- | --- | --- | --- |
| [owlrl 7.6.2, RDFS](products/compat-owlrl-7.6.2-rdfs.md) `compat-owlrl-7.6.2-rdfs` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [owlrl 7.6.2, OWL 2 RL](products/compat-owlrl-7.6.2-owlrl.md) `compat-owlrl-7.6.2-owlrl` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [owlrl 7.6.2, RDFS and OWL 2 RL](products/compat-owlrl-7.6.2-both.md) `compat-owlrl-7.6.2-both` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [pySHACL 0.40.2](products/compat-pyshacl-0.40.2.md) `compat-pyshacl-0.40.2` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [pySHACL 0.40.2, inference rdfs](products/compat-pyshacl-0.40.2-rdfs.md) `compat-pyshacl-0.40.2-rdfs` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [pySHACL 0.40.2, inference owlrl](products/compat-pyshacl-0.40.2-owlrl.md) `compat-pyshacl-0.40.2-owlrl` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [pySHACL 0.40.2, inference both](products/compat-pyshacl-0.40.2-both.md) `compat-pyshacl-0.40.2-both` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [rdflib 7.6.0](products/compat-rdflib-7.6.0.md) `compat-rdflib-7.6.0` | [behaviour of a product](../terms.md#product-behaviour) | [stable](../terms.md#stable) | [RDFLib project](../terms.md#publisher-rdflib) |
| [RDFox 7.7, Datalog](products/compat-rdfox-7.7-datalog.md) `compat-rdfox-7.7-datalog` | [behaviour of a product](../terms.md#product-behaviour) | [draft](../terms.md#draft) | [Oxford Semantic Technologies](../terms.md#publisher-oxford-semantic) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
