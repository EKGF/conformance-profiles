---
title: "What nobody wrote down"
parent: Start here
nav_order: 3
permalink: /start/rules/
description: "Step 3: how two rules find every company that the group controls, however long the chain is."
---

# What nobody wrote down

*Step 3 of 6. The standards: rules, such as SPARQL RL.*

Harbour Holding owns most of Harbour Property. Harbour Property owns most of Quayside House Ltd. So in the end, Harbour Holding decides what happens at Quayside House Ltd, and if the holding falls, that company is likely to fall with it.

Everyone in the meeting understands that. But it is in no system.

## If this, then that

A **rule** says what follows from what. We need two:

1. If X owns most of Y, then X *controls* Y.
2. If X controls Y, and Y controls Z, then X controls Z.

The second one is the clever one: it uses its own result. So it doesn't matter how long the chain is. Here there is one company in between. In a real group there can be ten, in six countries.

![Harbour Holding owns most of Harbour Property and of Harbour Logistics, and Harbour Property owns most of Quayside House Ltd. A dashed arrow is a fact that the rules found: Harbour Holding controls Quayside House Ltd. Marina Hotel Ltd is owned only in part, so it is not controlled.](../diagrams/loan-control-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Harbour Holding owns most of Harbour Property and of Harbour Logistics, and Harbour Property owns most of Quayside House Ltd. A dashed arrow is a fact that the rules found: Harbour Holding controls Quayside House Ltd. Marina Hotel Ltd is owned only in part, so it is not controlled.](../diagrams/loan-control-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Harbour Holding owns most of Harbour Property and of Harbour Logistics, and Harbour Property owns most of Quayside House Ltd. A dashed arrow is a fact that the rules found: Harbour Holding controls Quayside House Ltd. Marina Hotel Ltd is owned only in part, so it is not controlled.](../diagrams/loan-control-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Harbour Holding owns most of Harbour Property and of Harbour Logistics, and Harbour Property owns most of Quayside House Ltd. A dashed arrow is a fact that the rules found: Harbour Holding controls Quayside House Ltd. Marina Hotel Ltd is owned only in part, so it is not controlled.](../diagrams/loan-control-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

The dashed arrow is a new fact. Nobody entered it. The rules found it. They also found that each company controls the ones it owns most of, but those facts are not in the drawing.

Marina Hotel Ltd stays outside: the holding owns only a part of it. So its €3 million don't count.

> [!NOTE]
> Banks really do this. They have to add up what they lend to companies that belong together. The official rules look at more than ownership, for example at companies that can't survive without each other. You would write those as more rules.

## The rule is there for everyone to see

In many banks a rule like this is hidden in a program or in the formulas of a spreadsheet, and in each one it is a little different. Here it is one text, next to the data. The risk department can read it, an auditor can ask for it, and if the policy changes, you change it in one place.

## Derive or transform?

You can use rules in two ways, and it helps to keep them apart.

- To **derive** is to *add* facts that follow from the ones you have, as we did here.
- To **transform** is to write the facts in *other words*, for example because the report to the supervisor says "counterparty" where we say "borrower".

## Which language?

There are many languages for rules, and most belong to one product. W3C is now making a common one for RDF, **SPARQL 1.2 RL**. It is still a draft, so it can change.

Do you need rules? Not always. If definitions such as those in [step 2](meaning.md) are enough, you don't have to write any.

## What you know now

- A rule turns facts into new facts.
- A rule that uses its own result can follow a chain of any length.
- To derive is to add what follows. To transform is to say it in other words.

## For the curious

The two rules in SPARQL 1.2 RL, as in the draft of 22 December 2026:

```text
PREFIX ex: <https://id.example.org/def/>

RULE { ?x ex:controls ?y } WHERE { ?x ex:ownsMostOf ?y }
RULE { ?x ex:controls ?z } WHERE { ?x ex:controls ?y . ?y ex:controls ?z }
```

More on the page [Rules and Datalog](../families/rules.md).

Next: [Is it complete?](validation.md)
