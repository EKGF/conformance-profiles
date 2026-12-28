---
title: "RDFS-Plus"
nav_order: 11
permalink: /rdfs-plus/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/rdfs-plus"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# RDFS-Plus

You will only need this name if you read W3C's draft tests for RDF 1.2. One test uses it for its way of reasoning, and on 28 December 2026 that test is in the file but not in its list. We found no text of W3C that says what it means, so nobody can conform to it.

The name also occurs elsewhere, for a mix of RDFS and some parts of OWL. This profile is not a definition of that. If you look for something between RDFS and OWL, see [`owl2-rl-rdf-rules`](../owl/owl2-rl-rdf-rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | The name of an entailment regime in one W3C test for RDF 1.2 (opaque-iri, not yet approved). No W3C text says which rules it has. This profile exists only to read that test. |
| **Token** | `rdfs-plus` |
| **Address** | `https://ekgf.org/conformance-profiles/rdfs-plus` |
| **Family** | [RDFS and what follows](../../families/rdfs.md) |
| **Group** | [RDF and RDFS entailment](../../terms.md#group-entailment) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |
| **Tests** | <https://github.com/w3c/rdf-tests/tree/main/rdf/rdf12/rdf-semantics>: 1 case, opaque-iri, which is in the file but not in its list on 28 December 2026 |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
