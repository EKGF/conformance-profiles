---
title: "RDF-star and SPARQL-star"
nav_order: 4
permalink: /rdf-star-2021/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdf-star-2021"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDF-star and SPARQL-star

RDF-star was the idea to say something about a fact by putting the fact between special brackets. A Community Group at W3C described it in a report of 17 December 2021, together with SPARQL-star, the same for queries.

It is not a standard. The draft of RDF 1.2 took up the idea in another form, called triple terms. The two are not the same: RDF-star allows such a fact as the *subject* of another one, and RDF 1.2 doesn't. For new work see [`rdf12`](rdf12.md). Older products and data still use RDF-star.

More on the page [Two kinds of graphs](../../families/two-kinds-of-graphs.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Quoted triples as subject or object. RDF 1.2 took another way: triple terms, and only as object. |
| **Token** | `rdf-star-2021` |
| **Address** | `https://ekgf.org/conformance-profiles/rdf-star-2021` |
| **Family** | [RDF and its formats](../../families/rdf.md) |
| **Group** | [RDF data model](../../terms.md#group-rdf) |
| **Status** | [Community Group report](../../terms.md#community-group-report) |
| **Token is** | [draft](../../terms.md#draft) |
| **Specification** | [RDF-star and SPARQL-star](https://w3c-cg.github.io/rdf-star/cg-spec/2021-12-17.html) (2021-12-17) |
| **Publisher** | [W3C RDF-DEV Community Group](../../terms.md#publisher-rdf-dev-community-group) |
| **Access** | [free](../../terms.md#free) |
| **Is close to** | [RDF 1.2 Full](../rdf/rdf12.md) |
| **Tests** | <https://github.com/w3c-cg/rdf-star/tree/main/tests>: 222 cases: N-Triples 17, Turtle 47, TriG 34, SPARQL 97, semantics 27; W3C 3-clause BSD |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
