---
title: What a test suite says
parent: Claims and tests
nav_order: 2
permalink: /guide/what-tests-say/
description: What you may conclude from a test report, and what not.
---

# What a test suite says, and what it doesn't

A **test suite** is a set of small examples with the right answer. You give each example to a product and compare its answer with the right one.

## What it says

- **A test that does not pass shows a difference** between the product and the expected answer. Either the product is wrong, or the test is.
- **A test that passes shows that one example works.** No more than that.
- **Many tests that pass** give some trust, mostly for the subjects that have many tests.

The specification of OWL 2 says it openly: its tests are not complete. Passing them all is no proof that a product conforms.

## What it doesn't say

| Question | Why the tests don't answer it |
| --- | --- |
| Does it work for *all* data? | There are endlessly many inputs, and a few hundred examples |
| Is it fast? | Tests have small data. For speed there are benchmarks |
| Is it safe and reliable? | Not part of the standard, so not part of the tests |
| Is product A better than product B? | A higher number can come from subjects that you never use |
| Does it support my case? | Only if there is a test like it. Make one of your own |

> [!TIP]
> Ten examples from your own work say more about your case than a thousand from someone else. Keep them, and run them for every new version.

## Kinds of tests

| Kind | The question | Example |
| --- | --- | --- |
| Correct text | Does the product accept it? | A right file in Turtle |
| Wrong text | Does the product reject it? | A file with a missing quote |
| Result | Is the answer right? | A query with a table as the answer |
| Follows | Does the second graph follow from the first? | *M-20417 is a mortgage loan*, so *M-20417 is a loan* |
| Does not follow | Does the product stay silent? | *C-0093 is a loan*, so *C-0093 is a mortgage loan*: no |
| Contradiction | Does the product notice? | Something is both a loan and a building |

"Wrong text" and "does not follow" are easy to forget. A product that says yes to everything passes all other tests of yes and no.

## Five outcomes, not two

W3C has a small vocabulary for test results, called **EARL** (Evaluation and Report Language). It has five outcomes:

| Outcome | Meaning |
| --- | --- |
| passed | The answer was right |
| failed | The answer was wrong |
| can't tell | The answer was not clear enough to decide |
| inapplicable | The test is not about this product |
| untested | Nobody ran it |

"We don't support this" is not the same as "failed". An honest report has both. Beware of a percentage that leaves out the tests that were not run.

## Why a percentage can mislead

Suppose that a suite has 300 tests for reading and 20 for reasoning. A product that reads perfectly and can't reason at all passes 94%. So ask for the result per subject, and for the list of what did not pass.

## When the test is wrong

Tests are made by people, and some have mistakes. Drafts change too, and then a test may fit an older text. If a test does not pass:

1. Read the specification, not only the test.
2. Look if someone has reported it. The suites of W3C are on GitHub, where everybody can.
3. If you still think that the test is wrong, report it, and say so in your results. Don't leave the test out in silence.

## Which tests exist

| Family | Where | Size, our own count on 28 December 2026 |
| --- | --- | --- |
| [RDF formats](../families/rdf.md) | [w3c/rdf-tests](https://github.com/w3c/rdf-tests) | 993 for 1.1, and 351 more for 1.2 |
| [RDFS and what follows](../families/rdfs.md) | the same | 48 for 1.1, 29 for 1.2 |
| [SPARQL](../families/sparql.md) | the same | Hundreds for 1.1, and 271 more for 1.2 |
| [JSON-LD](../families/rdf.md) | [w3c/json-ld-api](https://github.com/w3c/json-ld-api/tree/main/tests) | 1,284 |
| [OWL 2](../families/owl.md) | [W3C's archive](https://www.w3.org/2009/11/owl-test/) | 355 approved |
| [SHACL](../families/shacl.md) | [w3c/data-shapes](https://github.com/w3c/data-shapes) | 120 for 1.0, 609 for the drafts of 1.2 |
| [SPARQL 1.2 RL](../families/rules.md) | the same | 394 |
| [RIF Core](../families/rules.md) | [W3C's archive](https://www.w3.org/2005/rules/test/repository/CoreTests.xml) | 46 |
| [Notation3](../families/n3.md) | [w3c-cg/N3](https://github.com/w3c-cg/N3/tree/master/tests) | About 1,300 |
| [Property graphs](../families/property-graphs.md) | See its page | Only community tests |

The number says how much work it is to run them, not how good they are.

## May I copy the tests?

Read the licence of each suite. W3C offers its suites under two licences, and you choose:

- One lets you change the tests. But then you may not use the result to claim that a product conforms to W3C's specification.
- The other lets you make such a claim. But then the tests must stay unchanged, and complete: W3C sees a selection as a change.

This is our reading, not legal advice. The [official page](https://www.w3.org/copyright/test-suites-licenses/) decides.

Next: [how to use the list in a product](use-the-list.md).
