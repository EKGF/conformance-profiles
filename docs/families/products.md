---
title: Copies of products
parent: The families
nav_order: 11
permalink: /families/products/
description: Compatibility profiles, for programs that must do the same as an existing one.
---

# Copies of products

Sometimes the question is not *does it follow the standard?* but *does it do the same as the program that I have now?* For that question this list has **compatibility profiles**.

## The problem

You have used a library for years, and you want to replace it with another one. Your own programs rely on what the old one does. That includes the places where a standard leaves a choice, and the places where the library does something extra, or something else. A test against the standard doesn't show those.

## An example

Take a validator for SHACL. The standard does not demand that a program derives facts first. One program may offer it as a setting. Then the same data, the same shapes and the same program can give two different reports, depending on that setting. A replacement has to give the same report *for the same setting*.

So each setting has a profile of its own.

## How the names are made

```text
compat-owlrl-7.6.2-rdfs
│      │     │     └── the setting
│      │     └──────── the exact version
│      └────────────── the product
└───────────────────── "a copy of the behaviour of"
```

The version is exact, because a next version may do something else, and may be right to do so.

## The profiles

| Product | What it is | Profiles |
| --- | --- | --- |
| owlrl 7.6.2 | A Python library that adds the facts that follow under RDFS or the rules of OWL 2 RL | [`compat-owlrl-7.6.2-rdfs`](../profiles/products/compat-owlrl-7.6.2-rdfs.md), [`compat-owlrl-7.6.2-owlrl`](../profiles/products/compat-owlrl-7.6.2-owlrl.md), [`compat-owlrl-7.6.2-both`](../profiles/products/compat-owlrl-7.6.2-both.md) |
| pySHACL 0.40.2 | A Python library that checks data with SHACL | [`compat-pyshacl-0.40.2`](../profiles/products/compat-pyshacl-0.40.2.md), [`compat-pyshacl-0.40.2-rdfs`](../profiles/products/compat-pyshacl-0.40.2-rdfs.md), [`compat-pyshacl-0.40.2-owlrl`](../profiles/products/compat-pyshacl-0.40.2-owlrl.md), [`compat-pyshacl-0.40.2-both`](../profiles/products/compat-pyshacl-0.40.2-both.md) |
| rdflib 7.6.0 | A Python library to read, write, store and query RDF | [`compat-rdflib-7.6.0`](../profiles/products/compat-rdflib-7.6.0.md) |
| RDFox 7.7 | A database for RDF with rules. The profile is only about its language for rules, as its public documentation describes it | [`compat-rdfox-7.7-datalog`](../profiles/products/compat-rdfox-7.7-datalog.md) |

## How to read them

- A compatibility profile is **never a profile of a standard**. It says which ones it is *close to*, and no more.
- A difference from a standard is not always a mistake. Standards leave choices open.
- It is **no judgement** about a product, and its makers have no part in it.
- This site has no results of tests of these products.

## When not to use them

If you want your data and rules to work with *any* product, test against the standard. Use a compatibility profile only for a replacement, and stop using it when the old program is gone.

Next: [how to read a claim](../guide/read-a-claim.md).
