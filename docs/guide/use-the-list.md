---
title: How to use the list in a product
parent: Claims and tests
nav_order: 3
permalink: /guide/use-the-list/
description: Tokens and addresses, in documentation, in data, in test reports and in code.
---

# How to use the list in a product

Every profile has two names:

| Name | Example | Use it |
| --- | --- | --- |
| **Token** | [`rdfs11`](../profiles/rdfs/rdfs11.md) | On a command line, in a settings file, in a test, in a table for people |
| **Address** | `https://ekgf.org/conformance-profiles/rdfs11` | In data, where a name must be unique in the world |

If W3C already has an address for exactly the same thing, the list uses that one. For example, the address of [`owl2-el`](../profiles/owl/owl2-el.md) is `http://www.w3.org/ns/owl-profile/EL`. The page of each profile shows the right address. Copy it from there and don't put it together yourself.

## In your documentation

Make a table. One line for each profile, and be open about what is missing.

| Profile | What the product does | Since | Limits |
| --- | --- | --- | --- |
| [`rdf11-turtle`](../profiles/rdf/rdf11-turtle.md) | reads, writes | 1.0 | |
| [`sparql11-query`](../profiles/sparql/sparql11-query.md) | answers | 2.0 | no `DESCRIBE` |
| [`shacl12-core`](../profiles/shacl/shacl12-core.md) | checks | 3.1 | draft of 17 December 2026 |

(The product in this table is invented.)

## In data

With RDF you can say which profile a file follows. Dublin Core, a widely used vocabulary, has a word for that:

```turtle
@prefix dct: <http://purl.org/dc/terms/> .

<https://example.org/loans.ttl>
    dct:conformsTo <https://ekgf.org/conformance-profiles/rdf11-turtle> .
```

A service for SPARQL can describe itself with [SPARQL Service Description](../families/sparql.md). It has a word for the language that the service supports, and one for the way of reasoning that it uses. Both take an address, and W3C has addresses for the usual ones.

## In tests

Write the token next to each test. Then a program can pick the tests that fit a product, and a report can count per profile.

- Name the profile that the test was **written for**, not all profiles that it might fit.
- A product may also run the tests of a profile that is contained in its own. [How to read "conforms to X"](read-a-claim.md) says when that is right, and when it isn't.
- If a test depends on a choice, such as the datatypes that count, write that down too.
- For a draft, add the date of the text.

## In code

Treat a token as a name from a fixed list, not as free text. Refuse a name that you don't know, with a clear message. Then a typing error doesn't turn into "no tests found, all passed".

There is a library for the programming language Rust, made from the same list. The [page of the repository](https://github.com/EKGF/conformance-profiles) explains it. For all other languages, read the list itself: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) is a Turtle file.

## Stable and draft

| Stability | What you can count on |
| --- | --- |
| **stable** | The token stays for ever, and keeps its meaning |
| **draft** | The token can still change or go away. Don't build on it without a plan |

This is about *our name*, not about the standard. The page of a profile shows both: the state of the token, and the status of the specification.

Next: [how to add a profile](add-a-profile.md).
