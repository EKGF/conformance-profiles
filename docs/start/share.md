---
title: "Share it, and choose"
parent: Start here
nav_order: 6
permalink: /start/share/
description: "Step 6: words that others already know, and which standards you need yourself."
---

# Share it, and choose

*Step 6 of 6. The standards: SKOS, DCAT, PROV and others.*

The mill was lucky: everyone used the word *supplies* in the same way. With ten organizations that doesn't happen by itself.

## Don't invent every word yourself

For many subjects there are ready-made words, with a meaning that is written down. They are called **shared vocabularies**.

| You want to say | Vocabulary |
| --- | --- |
| Which kinds of flour there are, and which is a kind of which | **SKOS** |
| Which datasets we have, and where you can get them | **DCAT** |
| Who is responsible for this data product, and what it is for | **DPROD** |
| Where this list came from, and who made it | **PROV** |
| What others may do with it | **ODRL** |

You use them next to words of your own. [Shared vocabularies](../families/vocabularies.md) shows them together in one example.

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

You know what these names are for: RDF, RDFS, OWL, rules, SHACL, SPARQL, SKOS, DCAT, PROV and ODRL. That is most of what you meet in this field. For any other word there is the [word list](../guide/words.md).

## Where next?

- [Which standard do I need?](../choose.md)
- [The map of all standards](../index.md#the-map)
- [How to read "conforms to X"](../guide/read-a-claim.md)
