---
title: How to read "conforms to X"
parent: Claims and tests
nav_order: 1
permalink: /guide/read-a-claim/
description: The parts of a good claim, the status of a text, and how profiles relate.
---

# How to read "conforms to X"

"Conforms to X" means: *does everything that X demands*. That only says something if you know what X is, which part the product does, and how somebody found out.

## From vague to clear

| A claim | What is missing |
| --- | --- |
| "Supports RDF" | Which formats? Which version? Reading or writing? |
| "OWL compliant" | Which size, and which of the two meanings? |
| "Supports SPARQL 1.2" | It is a draft. The text of which date? Which of the parts? |
| "GQL compatible" | The minimum, and which optional features? |

A clear claim has five parts:

1. **The product and its version.** *Example Store 3.2*
2. **The profile.** [`sparql11-query`](../profiles/sparql/sparql11-query.md)
3. **What the product does with it.** It reads, writes, checks, answers or derives.
4. **The choices.** For example the datatypes that it knows, the codes of optional features, or the date of a draft.
5. **The proof.** Which tests, which version of them, on what day, and *all* the results, also those that were not passed.

An example for an invented product:

> Example Store 3.2 evaluates [`sparql11-query`](../profiles/sparql/sparql11-query.md). Tests: the query tests of w3c/rdf-tests, version d50a268, on 28 December 2026. The full list of results is published, with an explanation for each test that did not pass.

## How sure is the text itself?

Look at the **status** of the text. For W3C:

| Status | What it means | Can it change? |
| --- | --- | --- |
| **Recommendation** | The standard. Reviewed widely and accepted by W3C's members | Corrections only, as a rule |
| **Candidate Recommendation** | Complete, says the group. Now others should try it out. There are two kinds: a *Snapshot* and a *Draft* with newer changes | Yes |
| **Working Draft** | Published for comments. The group may not agree on everything yet | Yes, a lot |
| **Group Note** | A useful text that isn't meant to be a standard | Not a standard |
| **Editor's Draft** | The working copy of the editors. The group has not published it | Yes, every day, and it can also be given up |
| **Community Group report** | From an open group that uses W3C's website. Not approved by W3C | Not a standard |
| **Member or Team Submission** | Sent in by members or staff, for discussion | Not a standard |

At ISO, the finished text is an **International Standard**. Corrections come out as a *Technical Corrigendum*. Before it is a standard, one stage is called *Committee Draft*.

A draft isn't bad. But two products that both "support the draft" may have read different texts. So a claim on a draft needs its **date**.

## What "is a profile of" tells you

The profiles in this list have relations. The most useful one is **is a profile of**. Read it with care, because it says something else for a language than for reasoning.

### For a language: smaller is inside larger

![Documents of OWL 2 EL are also documents of OWL 2 DL.](../diagrams/smaller-inside-larger-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Documents of OWL 2 EL are also documents of OWL 2 DL.](../diagrams/smaller-inside-larger-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Documents of OWL 2 EL are also documents of OWL 2 DL.](../diagrams/smaller-inside-larger-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Documents of OWL 2 EL are also documents of OWL 2 DL.](../diagrams/smaller-inside-larger-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

Every document of the smaller one is also one of the larger one. So:

- A product that accepts all of [`owl2-dl`](../profiles/owl/owl2-dl.md) accepts every document of [`owl2-el`](../profiles/owl/owl2-el.md).
- The other way round is not true.

### For reasoning: more follows

![What follows under simple entailment of RDF 1.1 also follows under RDFS 1.1.](../diagrams/more-follows-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![What follows under simple entailment of RDF 1.1 also follows under RDFS 1.1.](../diagrams/more-follows-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![What follows under simple entailment of RDF 1.1 also follows under RDFS 1.1.](../diagrams/more-follows-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![What follows under simple entailment of RDF 1.1 also follows under RDFS 1.1.](../diagrams/more-follows-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

Everything that follows under the simple one also follows under the richer one. So:

- A product that finds everything for [`rdfs11`](../profiles/rdfs/rdfs11.md) also finds everything for [`rdf11-simple-entailment`](../profiles/rdfs/rdf11-simple-entailment.md).
- But what does **not** follow under the simple one may well follow under the richer one. So a test that says "this does not follow" counts only for its own profile.

### Reading an error is another matter

A text can be wrong in version 1.1 and right in version 1.2. A product for 1.2 accepts it, and should. So it doesn't automatically do everything that a product for 1.1 does: it does not reject the same texts.

## The other relations

| Relation | Meaning |
| --- | --- |
| requires | You need the other one too. [`sparql11-update`](../profiles/sparql/sparql11-update.md) requires [`sparql11-query`](../profiles/sparql/sparql11-query.md) |
| has the parts | It is made of the others. [`shacl12-union`](../profiles/shacl/shacl12-union.md) has six parts |
| replaces | It takes the place of an older version |
| is close to | They have much in common. Nothing more follows from it |

## Questions for a supplier

1. Which profiles, by name? Which version of your product?
2. For each: do you read, write, check, answer or derive?
3. Which optional parts, and which datatypes?
4. May I see the results of all tests, with the version of the tests?
5. Which tests don't pass, and why?
6. What does the product do when it meets something that it doesn't support? An error is better than a silent wrong answer.

Next: [what a test suite says](what-tests-say.md).
