---
title: "Share it, and choose"
parent: Start here
nav_order: 6
permalink: /start/share/
description: "Step 6: where the number came from, words that others already know, and which standards you need yourself."
---

# Share it, and choose

*Step 6 of 6. The standards: FIBO, PROV, DCAT and others.*

The committee has its answer. Then somebody asks: *where does this number come from?* And next week, the supervisor asks the same.

So it is not enough to have the facts. You also have to say where they came from, who is responsible for them, and who may use them.

## Don't invent every word yourself

In this story we made up our own words: *owns most of*, *controls*, *loan*, *mortgage on*. That was fine for six pages. But every bank has these words, and so does every supervisor. If each makes its own, nobody can put the data together.

So look first for ready-made words, with a meaning that is written down. They are called **shared vocabularies**.

For finance there is **FIBO**, the Financial Industry Business Ontology. Legal entities, ownership, control, loans, borrowers and collateral are all in it, with definitions that people from many banks worked on, and as logic that programs can use. [What FIBO has for the words of this story](../families/vocabularies.md#fibo-the-words-of-finance) shows them side by side.

The others in this table are for questions that are the same in every industry.

| You want to say | Vocabulary |
| --- | --- |
| This legal entity controls that one, and is the borrower of this loan | [**FIBO**](../families/vocabularies.md#fibo-the-words-of-finance) |
| This total was made on Monday, from these three sources, by this program | [**PROV**](../profiles/vocabularies/prov-o.md) |
| Which datasets we have, and where you can get them | [**DCAT**](../profiles/vocabularies/dcat3.md) |
| Who is responsible for this data product, and what it is for | [**DPROD**](../profiles/vocabularies/dprod10.md) |
| Who may use it, and for what | [**ODRL**](../profiles/vocabularies/odrl22.md) |
| Which kinds of property there are, and which is a kind of which | [**SKOS**](../profiles/vocabularies/skos.md) |

You use them together, and next to words of your own for what is special about your bank. [Shared vocabularies](../families/vocabularies.md) has more about each of them.

For banks this is more than good manners. The Basel Committee has [principles for risk data](https://www.bis.org/publ/bcbs239.htm), known as BCBS 239, which ask large banks to bring their risk data together correctly and in time, also in a crisis. The standards here don't make a bank comply. But they help with exactly these things.

## Which ones do I need?

Not all of them. Start with what you want to do:

- **Join facts from several places:** RDF, and SPARQL to ask questions. This is where almost everyone starts.
- **Trust the data:** add SHACL.
- **Let programs work with the meaning:** add RDFS. Take OWL if you need precise definitions.
- **Find what follows from long chains or your own policy:** add rules.
- **Share the data with others:** use shared vocabularies.

[Which standard do I need?](../choose.md) has a longer list.

## Is this the only way?

No. There is a second world, of **property graphs**, with GQL and Cypher. It is strong when one application stores a network and searches for paths in it. The meaning of the words is then in the application, and not in the data. [Two kinds of graphs](../families/two-kinds-of-graphs.md) compares them.

## When somebody wants to sell you something

Sooner or later you will read *"supports RDF, OWL and SPARQL"*. You know now that these are different things. They also have versions and parts, so ask: *which one exactly, and how do you know?*

That is what this site is for in the first place. It has a [list with a short name for each part](../profiles/README.md), and it says [how to read such a claim](../guide/read-a-claim.md).

## What you know now

You know what these names are for: RDF, RDFS, OWL, rules, SHACL, SPARQL, FIBO, SKOS, DCAT, PROV and ODRL. That is most of what you meet in this field. For any other word there is the [word list](../guide/words.md).

## Where next?

- [Which standard do I need?](../choose.md)
- [The map of all standards](../index.md#the-map)
- [How to read "conforms to X"](../guide/read-a-claim.md)
