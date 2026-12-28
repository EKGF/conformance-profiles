---
title: "All profiles"
description: "Names for the parts and versions of RDF, OWL, SPARQL, SHACL and rule languages that a product can be tested against."
permalink: /profiles/
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# All profiles

Names for the parts and versions of RDF, OWL, SPARQL, SHACL and rule languages that a product can be tested against.

A program uses the token. The table says whose specification it is, how far that has come, and whether the address of the profile is ours.

## RDF data model

Graphs and datasets: which kinds of statements can be in the data.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [RDF 1.1](rdf11.md) | `rdf11` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.2 Basic](rdf12-basic.md) | `rdf12-basic` | [W3C](../terms.md#publisher-w3c) | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | ours |
| [RDF 1.2 Full](rdf12.md) | `rdf12` | [W3C](../terms.md#publisher-w3c) | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | ours |

## RDF and RDFS entailment

What follows from an RDF graph, with and without the RDF Schema vocabulary.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [Simple entailment (any version)](simple-entailment.md) | `simple-entailment` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/entailment/Simple` |
| [RDF entailment (any version)](rdf-entailment.md) | `rdf-entailment` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/entailment/RDF` |
| [RDFS entailment (any version)](rdfs.md) | `rdfs` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/entailment/RDFS` |
| [Datatype entailment (any version)](d-entailment.md) | `d-entailment` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/entailment/D` |
| [RDF 1.1 simple entailment](rdf11-simple-entailment.md) | `rdf11-simple-entailment` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.1 RDF entailment](rdf11-rdf-entailment.md) | `rdf11-rdf-entailment` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDFS 1.1](rdfs11.md) | `rdfs11` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.2 simple entailment](rdf12-simple-entailment.md) | `rdf12-simple-entailment` | [W3C](../terms.md#publisher-w3c) | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | ours |
| [RDF 1.2 RDF entailment](rdf12-rdf-entailment.md) | `rdf12-rdf-entailment` | [W3C](../terms.md#publisher-w3c) | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | ours |
| [RDFS 1.2](rdfs12.md) | `rdfs12` | [W3C](../terms.md#publisher-w3c) | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | ours |
| [RDFS-Plus](rdfs-plus.md) | `rdfs-plus` |  | [no standard](../terms.md#no-standard) | ours |

## Sets of recognized datatypes

Which datatypes a reasoner recognizes.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [Datatypes that RDF 1.1 requires](datatypes-rdf11.md) | `datatypes-rdf11` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [Datatypes that RDF 1.2 requires](datatypes-rdf12.md) | `datatypes-rdf12` | [W3C](../terms.md#publisher-w3c) | [Candidate Recommendation Draft](../terms.md#candidate-recommendation-draft) | ours |
| [Datatypes of OWL 2 RL](datatypes-owl2-rl.md) | `datatypes-owl2-rl` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |

## OWL 2 language

Which OWL 2 ontologies are allowed.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [OWL 2 Full](owl2-full.md) | `owl2-full` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/owl-profile/Full` |
| [OWL 2 DL](owl2-dl.md) | `owl2-dl` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/owl-profile/DL` |
| [OWL 2 EL](owl2-el.md) | `owl2-el` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/owl-profile/EL` |
| [OWL 2 QL](owl2-ql.md) | `owl2-ql` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/owl-profile/QL` |
| [OWL 2 RL](owl2-rl.md) | `owl2-rl` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/owl-profile/RL` |

## OWL semantics and rules

What follows from an OWL ontology.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [OWL 2 Direct Semantics](owl2-direct-semantics.md) | `owl2-direct-semantics` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/entailment/OWL-Direct` |
| [OWL 2 RDF-Based Semantics](owl2-rdf-based-semantics.md) | `owl2-rdf-based-semantics` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/entailment/OWL-RDF-Based` |
| [OWL 2 RL/RDF rules](owl2-rl-rdf-rules.md) | `owl2-rl-rdf-rules` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [OWL 2 RL/RDF rules with RDFS](owl2-rl-rdf-rules-rdfs.md) | `owl2-rl-rdf-rules-rdfs` | [W3C](../terms.md#publisher-w3c) | [no standard](../terms.md#no-standard) | ours |
| [pD\* (ter Horst)](pd-star.md) | `pd-star` | [Elsevier](../terms.md#publisher-elsevier) | [no standard](../terms.md#no-standard) | ours |

## SPARQL 1.1

Queries, updates, protocols and result formats of SPARQL 1.1.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [SPARQL 1.1 Query](sparql11-query.md) | `sparql11-query` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/sparql-service-description#SPARQL11Query` |
| [SPARQL 1.1 Update](sparql11-update.md) | `sparql11-update` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/sparql-service-description#SPARQL11Update` |
| [SPARQL 1.1 results in JSON](sparql11-results-json.md) | `sparql11-results-json` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SPARQL 1.1 results in CSV and TSV](sparql11-results-csv-tsv.md) | `sparql11-results-csv-tsv` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SPARQL 1.1 results in XML](sparql11-results-xml.md) | `sparql11-results-xml` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SPARQL 1.1 Protocol](sparql11-protocol.md) | `sparql11-protocol` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SPARQL 1.1 Service Description](sparql11-service-description.md) | `sparql11-service-description` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SPARQL 1.1 Federated Query](sparql11-federated-query.md) | `sparql11-federated-query` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SPARQL 1.1 Graph Store HTTP Protocol](sparql11-graph-store-protocol.md) | `sparql11-graph-store-protocol` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SPARQL 1.1 Entailment Regimes](sparql11-entailment.md) | `sparql11-entailment` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |

## SPARQL 1.2

Queries, updates, rules, protocols and result formats of SPARQL 1.2.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [SPARQL 1.2 Query](sparql12-query.md) | `sparql12-query` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 Query, basic](sparql12-query-basic.md) | `sparql12-query-basic` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 Update](sparql12-update.md) | `sparql12-update` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 results in JSON](sparql12-results-json.md) | `sparql12-results-json` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 results in CSV and TSV](sparql12-results-csv-tsv.md) | `sparql12-results-csv-tsv` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 results in XML](sparql12-results-xml.md) | `sparql12-results-xml` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 Protocol](sparql12-protocol.md) | `sparql12-protocol` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 Service Description](sparql12-service-description.md) | `sparql12-service-description` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 Federated Query](sparql12-federated-query.md) | `sparql12-federated-query` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 Graph Store Protocol](sparql12-graph-store-protocol.md) | `sparql12-graph-store-protocol` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 Entailment Regimes](sparql12-entailment.md) | `sparql12-entailment` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [SPARQL 1.2 RL](sparql12-rl.md) | `sparql12-rl` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |

## SHACL 1.0

Validation with SHACL of 2017 and its extensions.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [SHACL 1.0 Core](shacl10-core.md) | `shacl10-core` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SHACL 1.0 SPARQL](shacl10-sparql.md) | `shacl10-sparql` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [SHACL Advanced Features](shacl10-af.md) | `shacl10-af` | [W3C](../terms.md#publisher-w3c) | [Note](../terms.md#note) | ours |
| [SHACL JavaScript Extensions](shacl10-js.md) | `shacl10-js` | [W3C](../terms.md#publisher-w3c) | [Note](../terms.md#note) | ours |
| [SHACL Compact Syntax](shacl10-compact-syntax.md) | `shacl10-compact-syntax` | [W3C SHACL Community Group](../terms.md#publisher-shacl-community-group) | [Community Group report](../terms.md#community-group-report) | ours |

## SHACL 1.2

The parts of SHACL 1.2.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [SHACL 1.2 Core](shacl12-core.md) | `shacl12-core` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | `http://www.w3.org/ns/shacl/profile/core` |
| [SHACL 1.2 SPARQL-Related Features](shacl12-sparql.md) | `shacl12-sparql` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | `http://www.w3.org/ns/shacl/profile/sparql` |
| [SHACL 1.2 Node Expressions](shacl12-node-expr.md) | `shacl12-node-expr` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | `http://www.w3.org/ns/shacl/profile/node-expr` |
| [SHACL 1.2 Inference Rules](shacl12-inference-rules.md) | `shacl12-inference-rules` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | `http://www.w3.org/ns/shacl/profile/rules` |
| [SHACL 1.2 Profiling](shacl12-profiling.md) | `shacl12-profiling` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | `http://www.w3.org/ns/shacl/profile/profiling` |
| [SHACL 1.2 User Interfaces](shacl12-ui.md) | `shacl12-ui` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | `http://www.w3.org/ns/shacl/profile/ui` |
| [SHACL 1.2, all parts](shacl12-union.md) | `shacl12-union` |  | [Working Draft](../terms.md#working-draft) | `http://www.w3.org/ns/shacl/profile/union` |

## N3 and RIF

Two rule languages for RDF.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [Notation3](n3.md) | `n3` | [W3C N3 Community Group](../terms.md#publisher-n3-community-group) | [Community Group report](../terms.md#community-group-report) | ours |
| [Notation3 built-in functions](n3-builtins.md) | `n3-builtins` | [W3C N3 Community Group](../terms.md#publisher-n3-community-group) | [Community Group report](../terms.md#community-group-report) | ours |
| [RIF Core](rif-core.md) | `rif-core` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RIF Core entailment in SPARQL](rif-core-entailment.md) | `rif-core-entailment` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | `http://www.w3.org/ns/entailment/RIF` |

## Datalog

Levels of Datalog, by what a rule can contain.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [Datalog without recursion](datalog-nonrecursive.md) | `datalog-nonrecursive` |  | [no standard](../terms.md#no-standard) | ours |
| [Positive Datalog](datalog-positive.md) | `datalog-positive` |  | [no standard](../terms.md#no-standard) | ours |
| [Datalog with stratified negation](datalog-stratified.md) | `datalog-stratified` |  | [no standard](../terms.md#no-standard) | ours |
| [Datalog with stratified aggregates](datalog-stratified-aggregates.md) | `datalog-stratified-aggregates` |  | [no standard](../terms.md#no-standard) | ours |
| [Datalog built-ins](datalog-built-ins.md) | `datalog-built-ins` |  | [no standard](../terms.md#no-standard) | ours |

## RDF syntaxes

Text formats for RDF graphs and datasets.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [RDF 1.1 Turtle](rdf11-turtle.md) | `rdf11-turtle` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.2 Turtle](rdf12-turtle.md) | `rdf12-turtle` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [RDF 1.1 TriG](rdf11-trig.md) | `rdf11-trig` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.2 TriG](rdf12-trig.md) | `rdf12-trig` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [RDF 1.1 N-Triples](rdf11-n-triples.md) | `rdf11-n-triples` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.2 N-Triples](rdf12-n-triples.md) | `rdf12-n-triples` | [W3C](../terms.md#publisher-w3c) | [Candidate Recommendation](../terms.md#candidate-recommendation) | ours |
| [RDF 1.1 N-Quads](rdf11-n-quads.md) | `rdf11-n-quads` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.2 N-Quads](rdf12-n-quads.md) | `rdf12-n-quads` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [RDF 1.1 RDF/XML](rdf11-xml.md) | `rdf11-xml` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [RDF 1.2 RDF/XML](rdf12-xml.md) | `rdf12-xml` | [W3C](../terms.md#publisher-w3c) | [Working Draft](../terms.md#working-draft) | ours |
| [JSON-LD 1.1](json-ld11.md) | `json-ld11` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [JSON-LD 1.1 API](json-ld11-api.md) | `json-ld11-api` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |

## OWL syntaxes

Text formats for OWL 2 ontologies.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [OWL 2 Functional-Style Syntax](owl2-functional.md) | `owl2-functional` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [OWL 2 XML Serialization (OWL/XML)](owl2-xml.md) | `owl2-xml` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |
| [OWL 2 Manchester Syntax](owl2-manchester.md) | `owl2-manchester` | [W3C](../terms.md#publisher-w3c) | [Note](../terms.md#note) | ours |
| [OWL 2 Mapping to RDF Graphs](owl2-rdf-mapping.md) | `owl2-rdf-mapping` | [W3C](../terms.md#publisher-w3c) | [Recommendation](../terms.md#recommendation) | ours |

## Compatibility profiles

What one version of a product does.

| Profile | Token | Publisher | Status | Address |
| --- | --- | --- | --- | --- |
| [owlrl 7.6.2, RDFS](compat-owlrl-7.6.2-rdfs.md) | `compat-owlrl-7.6.2-rdfs` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [owlrl 7.6.2, OWL 2 RL](compat-owlrl-7.6.2-owlrl.md) | `compat-owlrl-7.6.2-owlrl` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [owlrl 7.6.2, RDFS and OWL 2 RL](compat-owlrl-7.6.2-both.md) | `compat-owlrl-7.6.2-both` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [pySHACL 0.40.2](compat-pyshacl-0.40.2.md) | `compat-pyshacl-0.40.2` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [pySHACL 0.40.2, inference rdfs](compat-pyshacl-0.40.2-rdfs.md) | `compat-pyshacl-0.40.2-rdfs` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [pySHACL 0.40.2, inference owlrl](compat-pyshacl-0.40.2-owlrl.md) | `compat-pyshacl-0.40.2-owlrl` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [pySHACL 0.40.2, inference both](compat-pyshacl-0.40.2-both.md) | `compat-pyshacl-0.40.2-both` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [rdflib 7.6.0](compat-rdflib-7.6.0.md) | `compat-rdflib-7.6.0` | [RDFLib project](../terms.md#publisher-rdflib) | [behaviour of a product](../terms.md#product-behaviour) | ours |
| [RDFox 7.7, Datalog](compat-rdfox-7.7-datalog.md) | `compat-rdfox-7.7-datalog` | [Oxford Semantic Technologies](../terms.md#publisher-oxford-semantic) | [behaviour of a product](../terms.md#product-behaviour) | ours |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
