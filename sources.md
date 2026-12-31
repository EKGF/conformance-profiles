# Sources

What the pages say, and where it was checked. Everything was read on **28 December 2026**, unless a line says otherwise.

## How it was read

- `www.w3.org` refused our program after a number of requests ("429, too many requests"). We did not try to get round that. So the texts of W3C were read in three other ways:
  - **API**: `https://api.w3.org/specifications/<short name>/versions`, W3C's own list of titles, dates and statuses.
  - **Repository**: the source text of the document in W3C's repository on GitHub. For drafts this is the newest text, which can be a few days newer than the published draft.
  - **Archive**: a copy of W3C's page at archive.org, listed at the end with its date.
- No text of an ISO standard was opened, and none of the free files that go with one: ISO does not allow the use of its content with AI tools. Names, numbers and dates come from ISO's catalogue page of GQL and from the project pages of the Serbian standards body, a member of ISO. What GQL and SQL/PGQ contain is second-hand, and the pages say so.
- Numbers of tests are our own counts in a fresh copy of the repositories. We count what the lists (manifests) of a suite name, not every file that is there.
- The examples are our own. RDF, SPARQL, SHACL and N3 examples were read by a parser. The examples for RDF 1.2, SPARQL 1.2 RL, Manchester, Functional and compact syntax, openCypher, Gremlin and PG Format were compared with the specification or documentation by eye.

## Dates and statuses of W3C documents (API)

| Short name | Title | Latest version | Status | Address |
| --- | --- | --- | --- | --- |
| `rdf-syntax-grammar` | RDF 1.1 XML Syntax | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-rdf-syntax-grammar-20140225/> |
| `REC-rdf-syntax` | Resource Description Framework (RDF) Model and Syntax Specification | 1999-02-22 | Recommendation | <https://www.w3.org/TR/1999/REC-rdf-syntax-19990222/> |
| `rdf11-concepts` | RDF 1.1 Concepts and Abstract Syntax | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/> |
| `rdf11-mt` | RDF 1.1 Semantics | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/> |
| `rdf-schema` | RDF Schema 1.1 | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-rdf-schema-20140225/> |
| `rdf11-primer` | RDF 1.1 Primer | 2014-06-24 | Note | <https://www.w3.org/TR/2014/NOTE-rdf11-primer-20140624/> |
| `rdf11-new` | What’s New in RDF 1.1 | 2014-02-25 | Note | <https://www.w3.org/TR/2014/NOTE-rdf11-new-20140225/> |
| `turtle` | RDF 1.1 Turtle | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-turtle-20140225/> |
| `trig` | RDF 1.1 TriG | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-trig-20140225/> |
| `n-triples` | RDF 1.1 N-Triples | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-n-triples-20140225/> |
| `n-quads` | RDF 1.1 N-Quads | 2014-02-25 | Recommendation | <https://www.w3.org/TR/2014/REC-n-quads-20140225/> |
| `rdf12-concepts` | RDF 1.2 Concepts and Abstract Data Model | 2026-11-16 | Candidate Recommendation Draft | <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/> |
| `rdf12-semantics` | RDF 1.2 Semantics | 2026-12-17 | Candidate Recommendation Draft | <https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/> |
| `rdf12-schema` | RDF 1.2 Schema | 2026-11-23 | Working Draft | <https://www.w3.org/TR/2026/WD-rdf12-schema-20261123/> |
| `rdf12-primer` | RDF 1.2 Primer | 2026-12-04 | Draft Note | <https://www.w3.org/TR/2026/DNOTE-rdf12-primer-20261204/> |
| `rdf12-new` | What’s New in RDF 1.2 | 2026-07-14 | Draft Note | <https://www.w3.org/TR/2026/DNOTE-rdf12-new-20260714/> |
| `rdf12-turtle` | RDF 1.2 Turtle | 2026-12-18 | Working Draft | <https://www.w3.org/TR/2026/WD-rdf12-turtle-20261218/> |
| `rdf12-trig` | RDF 1.2 TriG | 2026-11-26 | Working Draft | <https://www.w3.org/TR/2026/WD-rdf12-trig-20261126/> |
| `rdf12-n-triples` | RDF 1.2 N-Triples | 2026-12-22 | Candidate Recommendation Snapshot | <https://www.w3.org/TR/2026/CR-rdf12-n-triples-20261222/> |
| `rdf12-n-quads` | RDF 1.2 N-Quads | 2026-12-18 | Working Draft | <https://www.w3.org/TR/2026/WD-rdf12-n-quads-20261218/> |
| `rdf12-xml` | RDF 1.2 XML Syntax | 2026-12-10 | Working Draft | <https://www.w3.org/TR/2026/WD-rdf12-xml-20261210/> |
| `rdf12-interop` | RDF 1.2 Interoperability | 2026-07-23 | Draft Note | <https://www.w3.org/TR/2026/DNOTE-rdf12-interop-20260723/> |
| `json-ld11` | JSON-LD 1.1 | 2020-07-16 | Recommendation | <https://www.w3.org/TR/2020/REC-json-ld11-20200716/> |
| `json-ld11-api` | JSON-LD 1.1 Processing Algorithms and API | 2020-07-16 | Recommendation | <https://www.w3.org/TR/2020/REC-json-ld11-api-20200716/> |
| `json-ld` | JSON-LD 1.0 | 2020-11-03 | Retired | <https://www.w3.org/TR/2020/SPSD-json-ld-20201103/> |
| `rdf-canon` | RDF Dataset Canonicalization | 2024-05-21 | Recommendation | <https://www.w3.org/TR/2024/REC-rdf-canon-20240521/> |
| `rdfa-core` | RDFa Core 1.1 - Third Edition | 2015-03-17 | Recommendation | <https://www.w3.org/TR/2015/REC-rdfa-core-20150317/> |
| `owl2-overview` | OWL 2 Web Ontology Language Document Overview (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-overview-20121211/> |
| `owl2-primer` | OWL 2 Web Ontology Language Primer (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-primer-20121211/> |
| `owl2-new-features` | OWL 2 Web Ontology Language New Features and Rationale (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-new-features-20121211/> |
| `owl2-profiles` | OWL 2 Web Ontology Language Profiles (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/> |
| `owl2-syntax` | OWL 2 Web Ontology Language Structural Specification and Functional-Style Syntax (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/> |
| `owl2-conformance` | OWL 2 Web Ontology Language Conformance (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-conformance-20121211/> |
| `owl2-direct-semantics` | OWL 2 Web Ontology Language Direct Semantics (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/> |
| `owl2-rdf-based-semantics` | OWL 2 Web Ontology Language RDF-Based Semantics (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-rdf-based-semantics-20121211/> |
| `owl2-mapping-to-rdf` | OWL 2 Web Ontology Language Mapping to RDF Graphs (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-mapping-to-rdf-20121211/> |
| `owl2-xml-serialization` | OWL 2 Web Ontology Language XML Serialization (Second Edition) | 2012-12-11 | Recommendation | <https://www.w3.org/TR/2012/REC-owl2-xml-serialization-20121211/> |
| `owl2-manchester-syntax` | OWL 2 Web Ontology Language Manchester Syntax (Second Edition) | 2012-12-11 | Note | <https://www.w3.org/TR/2012/NOTE-owl2-manchester-syntax-20121211/> |
| `owl-features` | OWL Web Ontology Language Overview | 2004-02-10 | Recommendation | <https://www.w3.org/TR/2004/REC-owl-features-20040210/> |
| `owl-semantics` | OWL Web Ontology Language Semantics and Abstract Syntax | 2004-02-10 | Recommendation | <https://www.w3.org/TR/2004/REC-owl-semantics-20040210/> |
| `owl-guide` | OWL Web Ontology Language Guide | 2004-02-10 | Recommendation | <https://www.w3.org/TR/2004/REC-owl-guide-20040210/> |
| `rdf-sparql-query` | SPARQL Query Language for RDF | 2008-01-15 | Recommendation | <https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/> |
| `sparql11-overview` | SPARQL 1.1 Overview | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-overview-20130321/> |
| `sparql11-query` | SPARQL 1.1 Query Language | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-query-20130321/> |
| `sparql11-update` | SPARQL 1.1 Update | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-update-20130321/> |
| `sparql11-results-json` | SPARQL 1.1 Query Results JSON Format | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-results-json-20130321/> |
| `sparql11-results-csv-tsv` | SPARQL 1.1 Query Results CSV and TSV Formats | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-results-csv-tsv-20130321/> |
| `rdf-sparql-XMLres` | SPARQL Query Results XML Format (Second Edition) | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-rdf-sparql-XMLres-20130321/> |
| `sparql11-protocol` | SPARQL 1.1 Protocol | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-protocol-20130321/> |
| `sparql11-service-description` | SPARQL 1.1 Service Description | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-service-description-20130321/> |
| `sparql11-federated-query` | SPARQL 1.1 Federated Query | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-federated-query-20130321/> |
| `sparql11-http-rdf-update` | SPARQL 1.1 Graph Store HTTP Protocol | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-http-rdf-update-20130321/> |
| `sparql11-entailment` | SPARQL 1.1 Entailment Regimes | 2013-03-21 | Recommendation | <https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/> |
| `sparql12-query` | SPARQL 1.2 Query Language | 2026-12-22 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-query-20261222/> |
| `sparql12-update` | SPARQL 1.2 Update | 2026-12-22 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-update-20261222/> |
| `sparql12-results-json` | SPARQL 1.2 Query Results JSON Format | 2026-12-17 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-results-json-20261217/> |
| `sparql12-results-csv-tsv` | SPARQL 1.2 Query Results CSV and TSV Formats | 2026-11-19 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-results-csv-tsv-20261119/> |
| `sparql12-results-xml` | SPARQL 1.2 Query Results XML Format | 2026-12-10 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-results-xml-20261210/> |
| `sparql12-protocol` | SPARQL 1.2 Protocol | 2026-12-25 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-protocol-20261225/> |
| `sparql12-service-description` | SPARQL 1.2 Service Description | 2026-12-02 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-service-description-20261202/> |
| `sparql12-federated-query` | SPARQL 1.2 Federated Query | 2026-04-23 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-federated-query-20260423/> |
| `sparql12-graph-store-protocol` | SPARQL 1.2 Graph Store Protocol | 2026-11-19 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-graph-store-protocol-20261119/> |
| `sparql12-entailment` | SPARQL 1.2 Entailment Regimes | 2026-12-17 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-entailment-20261217/> |
| `sparql12-new` | What’s New in SPARQL 1.2 | 2026-07-14 | Draft Note | <https://www.w3.org/TR/2026/DNOTE-sparql12-new-20260714/> |
| `sparql12-rl` | SPARQL 1.2 RL | 2026-12-22 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/> |
| `shacl` | Shapes Constraint Language (SHACL) | 2017-07-20 | Recommendation | <https://www.w3.org/TR/2017/REC-shacl-20170720/> |
| `shacl-af` | SHACL Advanced Features | 2017-06-08 | Note | <https://www.w3.org/TR/2017/NOTE-shacl-af-20170608/> |
| `shacl-js` | SHACL JavaScript Extensions | 2017-06-08 | Note | <https://www.w3.org/TR/2017/NOTE-shacl-js-20170608/> |
| `shacl-ucr` | SHACL Use Cases and Requirements | 2017-07-20 | Note | <https://www.w3.org/TR/2017/NOTE-shacl-ucr-20170720/> |
| `shacl12-core` | SHACL 1.2 Core | 2026-12-17 | Working Draft | <https://www.w3.org/TR/2026/WD-shacl12-core-20261217/> |
| `shacl12-sparql` | SHACL 1.2 SPARQL-Related Features | 2026-11-19 | Working Draft | <https://www.w3.org/TR/2026/WD-shacl12-sparql-20261119/> |
| `shacl12-node-expr` | SHACL 1.2 Node Expressions | 2026-11-16 | Working Draft | <https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/> |
| `shacl12-inference-rules` | SHACL 1.2 Inference Rules | 2026-12-18 | Working Draft | <https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261218/> |
| `shacl12-profiling` | SHACL 1.2 Profiling | 2026-12-15 | Working Draft | <https://www.w3.org/TR/2026/WD-shacl12-profiling-20261215/> |
| `shacl12-ui` | SHACL 1.2 User Interfaces | 2026-12-23 | Working Draft | <https://www.w3.org/TR/2026/WD-shacl12-ui-20261223/> |
| `shacl12-rules` | SPARQL 1.2 RL | 2026-12-22 | Working Draft | <https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/> |
| `rif-overview` | RIF Overview (Second Edition) | 2013-02-05 | Note | <https://www.w3.org/TR/2013/NOTE-rif-overview-20130205/> |
| `rif-core` | RIF Core Dialect (Second Edition) | 2013-02-05 | Recommendation | <https://www.w3.org/TR/2013/REC-rif-core-20130205/> |
| `rif-bld` | RIF Basic Logic Dialect (Second Edition) | 2013-02-05 | Recommendation | <https://www.w3.org/TR/2013/REC-rif-bld-20130205/> |
| `rif-prd` | RIF Production Rule Dialect (Second Edition) | 2013-02-05 | Recommendation | <https://www.w3.org/TR/2013/REC-rif-prd-20130205/> |
| `rif-fld` | RIF Framework for Logic Dialects (Second Edition) | 2013-02-05 | Recommendation | <https://www.w3.org/TR/2013/REC-rif-fld-20130205/> |
| `rif-dtb` | RIF Datatypes and Built-Ins 1.0 (Second Edition) | 2013-02-05 | Recommendation | <https://www.w3.org/TR/2013/REC-rif-dtb-20130205/> |
| `rif-rdf-owl` | RIF RDF and OWL Compatibility (Second Edition) | 2013-02-05 | Recommendation | <https://www.w3.org/TR/2013/REC-rif-rdf-owl-20130205/> |
| `rif-test` | RIF Test Cases (Second Edition) | 2013-02-05 | Note | <https://www.w3.org/TR/2013/NOTE-rif-test-20130205/> |
| `dx-prof` | The Profiles Vocabulary | 2019-12-18 | Note | <https://www.w3.org/TR/2019/NOTE-dx-prof-20191218/> |
| `EARL10-Schema` | Evaluation and Report Language (EARL) 1.0 Schema | 2017-02-02 | Note | <https://www.w3.org/TR/2017/NOTE-EARL10-Schema-20170202/> |
| `EARL10-Guide` | Developer Guide for Evaluation and Report Language (EARL) 1.0 | 2017-02-02 | Note | <https://www.w3.org/TR/2017/NOTE-EARL10-Guide-20170202/> |
| `skos-reference` | SKOS Simple Knowledge Organization System Reference | 2009-08-18 | Recommendation | <https://www.w3.org/TR/2009/REC-skos-reference-20090818/> |
| `vocab-dcat-2` | Data Catalog Vocabulary (DCAT) - Version 2 | 2020-02-04 | Recommendation, superseded on 2024-08-22 | <https://www.w3.org/TR/2020/REC-vocab-dcat-2-20200204/> |
| `vocab-dcat-3` | Data Catalog Vocabulary (DCAT) - Version 3 | 2024-08-22 | Recommendation | <https://www.w3.org/TR/2024/REC-vocab-dcat-3-20240822/> |
| `prov-o` | PROV-O: The PROV Ontology | 2013-04-30 | Recommendation | <https://www.w3.org/TR/2013/REC-prov-o-20130430/> |
| `prov-constraints` | Constraints of the PROV Data Model | 2013-04-30 | Recommendation | <https://www.w3.org/TR/2013/REC-prov-constraints-20130430/> |
| `odrl-model` | ODRL Information Model 2.2 | 2018-02-15 | Recommendation | <https://www.w3.org/TR/2018/REC-odrl-model-20180215/> |
| `odrl-vocab` | ODRL Vocabulary & Expression 2.2 | 2018-02-15 | Recommendation | <https://www.w3.org/TR/2018/REC-odrl-vocab-20180215/> |

The vocabularies were read on 2026-12-30, from the pages themselves. Two more are not from W3C: DCMI Metadata Terms, 2020-01-20, <https://www.dublincore.org/specifications/dublin-core/dcmi-terms/2020-01-20/>, and DPROD 1.0 beta 2, <https://www.omg.org/spec/DPROD/1.0/Beta2/>. For DPROD the page of OMG says September 2026 (2026-09), and the cover of the PDF says May 2026. We use the page.

FIBO was read on 2026-12-31. From OMG, with the dates on the covers: Foundations 1.2 (2017-12), Business Entities 1.1 (2018-01, its cover says "Version 1.0"), Financial Business and Commerce 1.0 (2017-07) and Indices and Indicators 1.0 (2017-07), all below <https://www.omg.org/spec/EDMC-FIBO/>. From the EDM Council: the release of 2026-10-20, <https://github.com/edmcouncil/fibo/releases/tag/master_2026Q3>.

First versions, also from the API: OWL 2 first edition 2009-10-27, RIF first edition 2010-06-22, RDF Schema 1.0 2004-02-10, SHACL 1.2 Inference Rules 2026-09-17, Profiling 2026-07-02, User Interfaces 2026-05-26, SPARQL 1.2 RL 2025-12-09 (also reached with the older short name `shacl12-rules`). No entry in the API for `shacl12-overview`, `shacl12-cs` and `sparql12-concepts`.

## Statements and their sources, per page

| Page | Statement | Source |
| --- | --- | --- |
| rdf | Triples, IRIs, literals, datasets; programs conform to other specifications, not to Concepts itself; Full and Basic; triple terms; direction of text | Repository [w3c/rdf-concepts](https://github.com/w3c/rdf-concepts); archive of RDF 1.1 Concepts |
| rdf | What changed in 1.1 | Archive of "What's New in RDF 1.1" |
| rdf | How the formats extend one another; canonical forms; annotation syntax | Repositories [rdf-turtle](https://github.com/w3c/rdf-turtle), [rdf-trig](https://github.com/w3c/rdf-trig), [rdf-n-triples](https://github.com/w3c/rdf-n-triples), [rdf-n-quads](https://github.com/w3c/rdf-n-quads), [rdf-xml](https://github.com/w3c/rdf-xml) |
| rdf | A product for 1.2 also has to pass the tests for 1.1 | The comment in [rdf/rdf12/manifest.ttl](https://github.com/w3c/rdf-tests/blob/main/rdf/rdf12/manifest.ttl) |
| rdfs | The levels, required datatypes, endless list of `rdf:_n`, ill-typed values | Archive of RDF 1.1 Semantics; repository [w3c/rdf-semantics](https://github.com/w3c/rdf-semantics) |
| rdfs | Addresses without a version | Archive of <https://www.w3.org/ns/entailment/> |
| owl | Sizes, what each leaves out, the rules and what they guarantee (Theorem PR1) | Archive of OWL 2 Profiles |
| owl | Two meanings, exchange in RDF/XML, news since OWL 1, OWL 1 stays valid | Archive of OWL 2 Overview and New Features |
| owl, what-tests-say | The tests are not complete: passing proves nothing, failing does | Archive of OWL 2 Conformance, introduction |
| owl | 355 approved cases; 266 DL, 67 EL, 45 QL, 70 RL | Counted in <https://www.w3.org/2009/11/owl-test/approved/all.rdf> and the files for each profile beside it |
| owl | Large medical vocabularies use what EL has | Archive of OWL 2 New Features, use cases |
| sparql | Query forms, parts, news of 1.2, `SERVICE`, what CSV loses | Repositories w3c/sparql-query, -update, -protocol, -results-*, -federated-query, -service-description, -graph-store-protocol, -entailment |
| shacl | Core and SPARQL parts, report, subclasses in the data | Archive and repository [w3c/data-shapes](https://github.com/w3c/data-shapes) |
| shacl | News of 1.2; compact syntax listed as abandoned | `shacl12-overview` (editor's draft) and the README of the same repository |
| shacl | Three kinds of SPARQL processors, and which test needs which | Section "Conformance" of `shacl12-sparql`; `mf:requires` in the tests of [w3c/data-shapes](https://github.com/w3c/data-shapes), counted at commit `1dcbcbd` |
| shacl | The compact syntax of 1.0 and 1.2 has the same grammar and tests | Folders `shacl-compact-syntax` and `shacl12-cs` of the same repository, compared without line ends |
| shacl | Full and partial compliance | The test suite document in the same repository |
| sparql | 1.1 adds features to 1.0; the 484 tests of 1.0 and their change to RDF 1.1 | Status of <https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/>; [w3c/rdf-tests](https://github.com/w3c/rdf-tests), counted at commit `d50a268` |
| sparql | The address `sd:SPARQL10Query` | <https://www.w3.org/ns/sparql-service-description> |
| rules | RIF Core, BLD, PRD | Archive of RIF Overview and RIF Core |
| rules | `RULE`, layers, groups | `sparql12-rl` in w3c/data-shapes |
| rules | Results are only defined for rules that are well-formed and have a stratification | Sections 2, 4.2.4 and 4.4.1 of <https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/> |
| rules | Which rules run only once, and which dependencies are closed | Sections 4.1 and 4.3 of the same draft |
| rules | A stratified set of rules is also well-formed | Our choice, not in the draft. We read the 21 tests for layers: in each, every variable has a value before it is used |
| rules | Datalog | Title and date of Ceri, Gottlob, Tanca: <https://api.crossref.org/works/10.1109/69.43410>. Chapters of the book: <http://webdam.inria.fr/Alice/>. The levels are our own |
| rules | What `owl:sameAs` means with equality | OWL 2 Profiles, section 4.3, the table about equality: <https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules> |
| rules | New blank nodes in SPARQL 1.2 RL | <https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/#x6-5-evaluation-of-a-rule> |
| rules | SWRL: based on OWL and RuleML, and OWL DL with it is undecidable | Archive of <https://www.w3.org/submissions/SWRL/>; the page itself on 2026-12-30 |
| rules | SPIN: status, and what it is | <https://www.w3.org/submissions/spin-overview/>, read on 2026-12-30 |
| rules | RDF4J: no SPIN since 4.0, and one rule in SPARQL | <https://rdf4j.org/release-notes/4.0.0/>, <https://rdf4j.org/documentation/programming/repository/>, "Custom Inferencing". Read on 2026-12-30 |
| rules | RIF is not built on RDF, and can be used with it | <https://www.w3.org/TR/2013/REC-rif-rdf-owl-20130205/>, read on 2026-12-30 |
| rdf, rdfs, owl, rules, sparql, shacl, two-kinds-of-graphs | The examples with companies and loans give the answers on the pages: facts that follow, contradictions, the table and the report | Run on 2026-12-31 with inference-engine, rdflib and pySHACL, with the code as it is on the pages |
| rules | How Stardog, GraphDB, AllegroGraph, RDFox and Jena write rules; SWRL in Stardog and RDFox; the tab for SWRL in Protégé | The pages that the table links to, read on 2026-12-30. The examples are our own, compared with that documentation by eye. We did not run them |
| start | The code of the six steps gives the four facts about control, the contradiction, the report on the North Warehouse and the table of the answer | Run on 2026-12-31 with inference-engine (OWL 2 RL and the two rules), pySHACL and rdflib, with the code as it is on the pages |
| vocabularies | What each text says about conformance | SKOS Reference 1.8 and its integrity conditions S9, S13, S14, S27, S37 and S46; DCAT 3 and DCAT 2, section 4, and the status section of DCAT 3; DPROD, section 2; PROV-O 1.1; PROV-CONSTRAINTS, section 3; ODRL Information Model 1.2, 1.3, 3.2 and 3.4; PROF, sections 1, 2 and 11; EARL Developer Guide, section 4. DCMI Metadata Terms has no such section |
| vocabularies | 238 test cases of PROV-CONSTRAINTS for RDF: 176 PASS and 62 FAIL in the names | The list <https://dvcs.w3.org/hg/prov/raw-file/default/testcases/rdf-tests.txt>, counted on 2026-12-30 |
| vocabularies | What it means to conform to FIBO | Foundations 1.2, clause 2.2.1; clause 2 of the other three parts refers to it. The repository of the EDM Council has no such text |
| vocabularies | What FIBO has for the words of the story, and what a mortgage is | The definitions and notes in the ontologies CorporateControl, Loans, CommercialLoans, Mortgages and Debt of the EDM Council |
| vocabularies | The example conforms to DPROD | Validated with <https://www.omg.org/spec/DPROD/20260601/dprod-shapes.ttl> on 2026-12-31 |
| vocabularies | DCAT-AP 3.0.0 | <https://semiceu.github.io/DCAT-AP/releases/3.0.0/> |
| two-kinds-of-graphs | HermiT, RDFox and inference-engine as examples of reasoners and rule engines | <http://www.hermit-reasoner.com/>, <https://docs.oxfordsemantic.tech/7.7/reasoning.html> and <https://github.com/legra-ai/inference-engine>, read on 2026-12-30. The conclusion and the contradiction in the example were calculated with inference-engine. |
| rules | Virtuoso: rules with SPIN, only in the commercial edition | Answers of its maker OpenLink in its forum, <https://community.openlinksw.com/t/reasoning-with-owl-unionof-and-owl-intersectionof/3668>, and the comparison of editions on <https://www.openlinksw.com/virtuoso/>. Read on 2026-12-30 |
| rules | RuleML | Only what SWRL says about it. On 2026-12-30 `ruleml.org` had articles about other things and seemed to be in other hands, so we don't link to it |
| n3 | Everything about the language, "not a W3C Standard" | <https://w3c-cg.github.io/N3/reports/20230703/> and `builtins.html` beside it; archive of the Team Submission |
| pd-star | Title, author, date | <https://api.crossref.org/works/10.1016/j.websem.2005.06.001>; OWL 2 Profiles names it as an inspiration |
| read-a-claim | Meaning of the statuses | Archive of the W3C Process |
| what-tests-say | Five outcomes | Archive of EARL 1.0 Schema |
| what-tests-say | Two licences for tests | Archive of <https://www.w3.org/copyright/test-suites-licenses/> |
| use-the-list | Addresses of OWL profiles | Archive of <https://www.w3.org/ns/owl-profile/> |
| products | Settings of pySHACL 0.40.2 | <https://raw.githubusercontent.com/RDFLib/pySHACL/v0.40.2/README.md> |
| products | rdflib 7.6.0 | <https://raw.githubusercontent.com/RDFLib/rdflib/7.6.0/README.md> |
| products | RDFox 7.7, only its public documentation | <https://docs.oxfordsemantic.tech/7.7/reasoning.html>, <https://docs.oxfordsemantic.tech/7.7/tuple-tables.html> (new nodes) and <https://docs.oxfordsemantic.tech/7.7/data-stores.html> (equality is off at first) |
| products | owlrl 7.6.2: the three settings | The program itself, <https://pypi.org/project/owlrl/7.6.2/> |

## Property graphs

| Statement | Source |
| --- | --- |
| Purpose of openCypher, trademark, GQL published in April 2024 | <https://opencypher.org/>, <https://raw.githubusercontent.com/opencypher/openCypher/2024.3/README.adoc> |
| `MATCH` and `RETURN` in GQL; `MERGE` is not in GQL | <https://neo4j.com/docs/cypher-manual/current/appendix/gql-conformance/> and `additional-cypher/` below it |
| Cypher 5 and Cypher 25 | <https://neo4j.com/docs/cypher-manual/current/queries/select-version/> |
| Minimum and optional features of GQL (second-hand) | <https://learn.microsoft.com/en-us/fabric/graph/gql-conformance>, <https://github.com/opengql/tck> |
| GQL and SQL/PGQ: a language, and views on tables with queries that only read | Summary of <https://arxiv.org/abs/2112.06217>, of 2021, so before publication |
| Dates of the ISO texts, corrections, next editions | GQL: <https://iss.rs/en/project/show/iso:proj:76120>, correction <https://iss.rs/en/project/show/iso:proj:93701>, next edition <https://iss.rs/en/project/show/iso:proj:89917>. SQL/PGQ: <https://iss.rs/en/project/show/iso:proj:79473>, correction <https://iss.rs/en/project/show/iso:proj:93698>, next edition <https://iss.rs/en/project/show/iso:proj:87342> |
| The wish that patterns mean the same in both | <https://www.gqlstandards.org/> |
| Gremlin: versions, no other specification, advice to run the tests | <https://tinkerpop.apache.org/docs/3.8.3/dev/provider/>, `reference/` beside it; versions and dates: <https://tinkerpop.apache.org/download.html> |
| GraphSON, GraphBinary, GraphML in TinkerPop | <https://tinkerpop.apache.org/docs/3.8.3/dev/io/>, <https://tinkerpop.apache.org/docs/4.0.0-beta.4/dev/io/> |
| PGQL 2.1 | <https://pgql-lang.org/spec/2.1/> |
| GSQL 4.3 | <https://www.tigergraph.com/docs/gsql-ref/4.3/intro/> |
| PG Format | <https://pg-format.github.io/specification/> |
| YARS-PG | <https://raw.githubusercontent.com/lszeremeta/yarspg/v5.0.0/README.md>, <https://github.com/lszeremeta/yarspg/releases> |
| JSON Graph Format | <https://jsongraphformat.info/> |
| CSV forms | <https://neo4j.com/docs/operations-manual/current/tutorial/neo4j-admin-import/>, <https://docs.aws.amazon.com/neptune/latest/userguide/bulk-load-tutorial-format-opencypher.html>, <https://docs.aws.amazon.com/neptune/latest/userguide/bulk-load-tutorial-format-gremlin.html> |
| GraphML itself | <http://graphml.graphdrawing.org/specification.html>, read in copies at archive.org of 13 December 2025 and 2 January 2026, because the site was out of service |
| PG-Schema, G-CORE, OneGraph, the two translations | <https://arxiv.org/abs/2211.10962>, <https://arxiv.org/abs/1712.01550>, <https://arxiv.org/abs/2110.13348>, <https://arxiv.org/abs/1409.3288>, <https://arxiv.org/abs/2610.33499> (summaries only) |
| PG-Keys | Title and date: <https://api.crossref.org/works/10.1145/3448016.3457561> |
| RDF-star | <https://w3c-cg.github.io/rdf-star/cg-spec/2021-12-17.html> |
| RDF 1.2 Interoperability is not about property graphs | <https://www.w3.org/TR/2026/DNOTE-rdf12-interop-20260723/>; date from the API |
| Numbers of tests for GQL, openCypher, Gremlin, PG Format | Counted in <https://github.com/opengql/tck>, <https://github.com/opencypher/openCypher/tree/1.0.0-M23/tck>, <https://github.com/apache/tinkerpop/tree/3.8.3/gremlin-test>, <https://github.com/pg-format/pg-test-suite> |

"What each is good at" on the page *Two kinds of graphs* is our own judgement.

## Other dates on the pages

Dates of specifications are in `profiles.ttl` and, for W3C, in the first table. These are the others. A test compares the pages with this file.

| What | Date | Source |
| --- | --- | --- |
| Notation3, Team Submission, first and last version | 2008-01-14, 2011-03-28 | The addresses in the archive copy of the Team Submission |
| SWRL, Member Submission | 2004-05-21 | The archive copy of <https://www.w3.org/submissions/SWRL/> |
| SPIN, Member Submission | 2011-02-22 | <https://www.w3.org/submissions/spin-overview/> |
| GQL, Technical Corrigendum 1 | 2026-07-31 | See above |
| SQL/PGQ, Technical Corrigendum 1 | 2026-08-03 | See above |
| PG-Schema, first and last version | 2022-11-20, 2023-07-08 | arXiv |
| PG-Keys | 2021-06-09 | Crossref |
| G-CORE | 2017-12-06 | arXiv |
| *Graph? Yes! Which one? Help!* (OneGraph) | 2021-10-26 | arXiv |
| *Reconciliation of RDF\* and Property Graphs* | 2014-09-11 | arXiv |
| *Translating RDF 1.2 Graphs to Property Graphs* | 2026-10-24 | arXiv |
| Neo4j release 2025.06, with Cypher 25 | 2025-06 | The page on Cypher 5 and Cypher 25 above |
| SHACL 1.2 parts and SPARQL 1.2 RL, first drafts | See the first table | API |

## Revisions of the test suites that were counted

| Repository | Revision |
| --- | --- |
| w3c/rdf-tests | `d50a26826f57`, 21 December 2026 |
| w3c/data-shapes | `1dcbcbdf7bb5`, 28 December 2026 |
| w3c/json-ld-api | `fd4f7eb41f67`, 18 November 2026 |
| w3c-cg/N3 | `1d29dea774d3`, 23 August 2026 |
| RIF Core | `CoreTests.xml`, version 1.22, archive copy |

## Archive copies

| Page | Copy of | Address of the copy |
| --- | --- | --- |
| <https://www.w3.org/2005/rules/test/repository/CoreTests.xml> | 2026-11-27 | <https://web.archive.org/web/20261127115513/https://www.w3.org/2005/rules/test/repository/CoreTests.xml> |
| <https://www.w3.org/2021/12/rdf-star.html> | 2026-12-06 | <https://web.archive.org/web/20261206090312/https://www.w3.org/2021/12/rdf-star.html> |
| <https://www.w3.org/TR/2004/REC-owl-features-20040210/> | 2026-12-23 | <https://web.archive.org/web/20261223184455/https://www.w3.org/TR/2004/REC-owl-features-20040210/> |
| <https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/> | 2026-12-22 | <https://web.archive.org/web/20261222101311/https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/> |
| <https://www.w3.org/TR/2012/NOTE-owl2-manchester-syntax-20121211/> | 2026-12-20 | <https://web.archive.org/web/20261220192437/https://www.w3.org/TR/2012/NOTE-owl2-manchester-syntax-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-conformance-20121211/> | 2026-12-12 | <https://web.archive.org/web/20261212193931/https://www.w3.org/TR/2012/REC-owl2-conformance-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/> | 2026-12-17 | <https://web.archive.org/web/20261217061451/https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-mapping-to-rdf-20121211/> | 2026-12-20 | <https://web.archive.org/web/20261220111604/https://www.w3.org/TR/2012/REC-owl2-mapping-to-rdf-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-new-features-20121211/> | 2026-11-27 | <https://web.archive.org/web/20261127063713/https://www.w3.org/TR/2012/REC-owl2-new-features-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-overview-20121211/> | 2026-12-16 | <https://web.archive.org/web/20261216110532/https://www.w3.org/TR/2012/REC-owl2-overview-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-primer-20121211/> | 2026-12-14 | <https://web.archive.org/web/20261214213648/https://www.w3.org/TR/2012/REC-owl2-primer-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/> | 2026-12-12 | <https://web.archive.org/web/20261212191121/https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-rdf-based-semantics-20121211/> | 2026-12-12 | <https://web.archive.org/web/20261212190017/https://www.w3.org/TR/2012/REC-owl2-rdf-based-semantics-20121211/> |
| <https://www.w3.org/TR/2012/REC-owl2-xml-serialization-20121211/> | 2026-12-12 | <https://web.archive.org/web/20261212193944/https://www.w3.org/TR/2012/REC-owl2-xml-serialization-20121211/> |
| <https://www.w3.org/TR/2013/REC-rif-core-20130205/> | 2026-12-05 | <https://web.archive.org/web/20261205151453/https://www.w3.org/TR/2013/REC-rif-core-20130205/> |
| <https://www.w3.org/TR/2013/REC-sparql11-overview-20130321/> | 2026-12-15 | <https://web.archive.org/web/20261215041605/https://www.w3.org/TR/2013/REC-sparql11-overview-20130321/> |
| <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/> | 2026-12-19 | <https://web.archive.org/web/20261219194803/https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/> |
| <https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/> | 2026-12-12 | <https://web.archive.org/web/20261212195221/https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/> |
| <https://www.w3.org/TR/2014/REC-turtle-20140225/> | 2026-12-12 | <https://web.archive.org/web/20261212195318/https://www.w3.org/TR/2014/REC-turtle-20140225/> |
| <https://www.w3.org/TR/2020/REC-json-ld11-20200716/> | 2026-12-12 | <https://web.archive.org/web/20261212200249/https://www.w3.org/TR/2020/REC-json-ld11-20200716/> |
| <https://www.w3.org/TR/EARL10-Schema/> | 2026-12-20 | <https://web.archive.org/web/20261220191717/https://www.w3.org/TR/EARL10-Schema/> |
| <https://www.w3.org/TR/dx-prof/> | 2026-12-12 | <https://web.archive.org/web/20261212202514/https://www.w3.org/TR/dx-prof/> |
| <https://www.w3.org/TR/rdf-canon/> | 2026-12-12 | <https://web.archive.org/web/20261212202558/https://www.w3.org/TR/rdf-canon/> |
| <https://www.w3.org/TR/rdf11-new/> | 2026-12-12 | <https://web.archive.org/web/20261212195158/https://www.w3.org/TR/rdf11-new/> |
| <https://www.w3.org/TR/rif-bld/> | 2026-12-12 | <https://web.archive.org/web/20261212203607/https://www.w3.org/TR/rif-bld/> |
| <https://www.w3.org/TR/rif-overview/> | 2026-12-12 | <https://web.archive.org/web/20261212151022/https://www.w3.org/TR/rif-overview/> |
| <https://www.w3.org/TR/rif-prd/> | 2026-12-22 | <https://web.archive.org/web/20261222162713/https://www.w3.org/TR/rif-prd/> |
| <https://www.w3.org/TR/rif-test/> | 2026-11-28 | <https://web.archive.org/web/20261128030441/https://www.w3.org/TR/rif-test/> |
| <https://www.w3.org/TeamSubmission/n3/> | 2026-12-15 | <https://web.archive.org/web/20261215181603/https://www.w3.org/TeamSubmission/n3/> |
| <https://www.w3.org/copyright/test-suite-license-2023/> | 2026-12-09 | <https://web.archive.org/web/20261209115610/https://www.w3.org/copyright/test-suite-license-2023/> |
| <https://www.w3.org/copyright/test-suites-licenses/> | 2026-12-09 | <https://web.archive.org/web/20261209115605/https://www.w3.org/copyright/test-suites-licenses/> |
| <https://www.w3.org/ns/entailment/> | 2026-12-11 | <https://web.archive.org/web/20261211140458/https://www.w3.org/ns/entailment/> |
| <https://www.w3.org/ns/owl-profile/> | 2026-12-11 | <https://web.archive.org/web/20261211140501/https://www.w3.org/ns/owl-profile/> |
| <https://www.w3.org/policies/process/> | 2026-12-24 | <https://web.archive.org/web/20261224110725/https://www.w3.org/policies/process/> |
| <https://www.w3.org/submissions/SWRL/> | 2026-12-23 | <https://web.archive.org/web/20261223215104/https://www.w3.org/submissions/SWRL/> |
