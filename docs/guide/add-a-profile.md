---
title: How to add a profile
parent: Claims and tests
nav_order: 4
permalink: /guide/add-a-profile/
description: When something deserves a profile, and how to propose it.
---

# How to add a profile

Anyone can propose a profile, or a correction. You don't have to be a programmer.

## Does it need a profile?

Ask three questions:

1. **Can a product follow it, or not?** There must be a text that says what is right. A benchmark, a tool or a general idea is no profile.
2. **Will somebody name it in a claim or a test?** If nobody needs the name, leave it out. A stable token can never be removed.
3. **Is it really something new?** Look in [all profiles](../profiles/README.md) first. A new date of the same draft gets no new profile.

Some things are better as a *choice* that goes with a profile: which datatypes, or which optional features of GQL. A profile for each combination would be endless.

## Choose the token

- Small letters, digits, and a single `-` or `.` between them: [`sparql11-query`](../profiles/sparql/sparql11-query.md)
- With the version, if there is more than one, or may be one day
- With the name of the maker, if the bare name would mislead: [`neo4j-cypher-25`](../profiles/property-graphs/neo4j-cypher-25.md)
- For a copy of a product: `compat-`, the product, the exact version, and the setting

## Collect the facts

| Fact | Where from |
| --- | --- |
| Name and one sentence of description | In your own words. Don't copy |
| Address of the publisher, if there is one | The publisher. It must mean *exactly* the same |
| Specification with version and date | The text of that version, not "the latest" |
| Status | The text itself: standard, draft, report, or none |
| Free or paid | The page of the publisher |
| Tests, with their licence | The publisher, or a clear note that they are from others |
| Relations with other profiles | Only what the specification supports |

If you don't know something, say so. An open question is better than a guess.

## Send it

- **Not a programmer?** Open an [issue on GitHub](https://github.com/EKGF/conformance-profiles/issues) with the facts from the table.
- **A programmer?** Change the file `profiles.ttl` and send a pull request. [How to change the list](../../CONTRIBUTING.md) has the technical steps.

A new profile starts as *draft*. It becomes *stable* when its specification is finished, the name is settled and somebody needs it.

## Write the text for its page

Most profiles have a short text on their page. A good one:

- can be read alone, by someone who came from a search engine
- says what the profile is for before it says how it works
- explains every technical word, or links to [Words](words.md)
- has at most one small example, made by yourself
- calls a draft a draft, and names its date
- doesn't praise and doesn't judge.
