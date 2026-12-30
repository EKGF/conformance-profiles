---
title: "Facts that travel"
parent: Start here
nav_order: 1
permalink: /start/facts/
description: "Step 1: why three organizations cannot simply join their lists, and what RDF does about it."
---

# Facts that travel

*Step 1 of 6. The standard: RDF.*

Three organizations each have a list.

| Who | What is in their list |
| --- | --- |
| The mill | *Customer 12: the wholesaler* |
| The wholesaler | *Client 12: the bakery*<br>*Client 13: the kiosk* |
| The bakery | *Employee: Ada*<br>*Phone: 555 0123* |

Put them together and it goes wrong at once. Is customer 12 the same as client 12? No: one is a wholesaler and the other a bakery. A person sees that. A program doesn't.

## Two simple ideas

**RDF** solves this with two ideas.

**1. Every fact has the same form.** Three parts: who, does what, to whom.

- *The mill – supplies – the wholesaler*
- *The wholesaler – supplies – the bakery*
- *Ada – works for – the bakery*

**2. Everything has a name that is unique in the whole world.** It looks like a web address, for example `http://example.org/bakery`. Nobody else uses that name for something else. So "12" can't be mixed up any more.

Now you can put the facts of all three together, and they fit:

![The mill supplies the wholesaler. The wholesaler supplies the bakery and the kiosk. Ada works for the bakery.](../diagrams/joined-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![The mill supplies the wholesaler. The wholesaler supplies the bakery and the kiosk. Ada works for the bakery.](../diagrams/joined-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![The mill supplies the wholesaler. The wholesaler supplies the bakery and the kiosk. Ada works for the bakery.](../diagrams/joined-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![The mill supplies the wholesaler. The wholesaler supplies the bakery and the kiosk. Ada works for the bakery.](../diagrams/joined-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

Such a network of facts is called a **graph**. No one had to agree on one big table first. Each organization keeps its own facts, and they join where the names are the same.

> [!NOTE]
> Joining works only if they use the same name for the same thing. RDF makes that possible, but people still have to do it.

## What you know now

- A **fact** has three parts. In RDF it is called a **triple**.
- A **graph** is a set of facts that hang together.
- RDF says what a fact *is*. You can write it in several file formats, such as Turtle or JSON-LD, and it stays the same fact.

## For the curious

This is the graph in the format **Turtle**. `ex:` is short for `http://example.org/`.

```turtle
@prefix ex: <http://example.org/> .

ex:mill       ex:supplies ex:wholesaler .
ex:wholesaler ex:supplies ex:bakery , ex:kiosk .

ex:bakery a ex:Bakery ;            # "a" means "is a"
          ex:phone "555 0123" .
ex:kiosk  a ex:Shop .
ex:ada    a ex:Person ;
          ex:worksFor ex:bakery .
```

More on the page [RDF and its formats](../families/rdf.md).

Next: [What the words mean](meaning.md).
