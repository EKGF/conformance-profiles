---
title: "What nobody wrote down"
parent: Start here
nav_order: 3
permalink: /start/rules/
description: "Step 3: how a rule finds the long way from the mill to the shops."
---

# What nobody wrote down

*Step 3 of 6. The standards: rules, such as SPARQL RL.*

The mill supplies the wholesaler. The wholesaler supplies the bakery. So bad flour from the mill can end up at the bakery. But that fact is in nobody's list.

## If this, then that

A **rule** says what follows from what. We need two:

1. If X supplies Y, then Y *depends on* X.
2. If Z depends on Y, and Y depends on X, then Z depends on X.

The second one is the clever one: it uses its own result. So it doesn't matter how long the chain is. With one wholesaler in between it works, and with ten it works too.

![The mill supplies the wholesaler, and the wholesaler supplies the bakery and the kiosk. A dashed arrow is a fact that a rule found: the bakery depends on the mill, and the kiosk depends on the mill.](../diagrams/derived-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![The mill supplies the wholesaler, and the wholesaler supplies the bakery and the kiosk. A dashed arrow is a fact that a rule found: the bakery depends on the mill, and the kiosk depends on the mill.](../diagrams/derived-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![The mill supplies the wholesaler, and the wholesaler supplies the bakery and the kiosk. A dashed arrow is a fact that a rule found: the bakery depends on the mill, and the kiosk depends on the mill.](../diagrams/derived-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![The mill supplies the wholesaler, and the wholesaler supplies the bakery and the kiosk. A dashed arrow is a fact that a rule found: the bakery depends on the mill, and the kiosk depends on the mill.](../diagrams/derived-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

The dashed arrows are new facts. Nobody typed them in. The rules found them. They also found the short steps, such as *the wholesaler depends on the mill*, but those are not in the drawing.

## Derive or transform?

You can use rules in two ways, and it helps to keep them apart.

- To **derive** is to *add* facts that follow from the ones you have, as we did here.
- To **transform** is to write the facts in *other words*, for example because the program of the food inspectors says "receives goods from" where we say "depends on".

## Which language?

There are many languages for rules, and most belong to one product. W3C is now making a common one for RDF, **SPARQL 1.2 RL**. It is still a draft, so it can change.

Do you need rules? Not always. If *"is a kind of"* and *"nothing is both"* are enough, as in [step 2](meaning.md), you don't have to write any.

## What you know now

- A rule turns facts into new facts.
- A rule that uses its own result can follow a chain of any length.
- To derive is to add what follows. To transform is to say it in other words.

## For the curious

The two rules in SPARQL 1.2 RL, as in the draft of 22 December 2026:

```text
PREFIX ex: <http://example.org/>

RULE { ?y ex:dependsOn ?x } WHERE { ?x ex:supplies ?y }
RULE { ?z ex:dependsOn ?x } WHERE { ?z ex:dependsOn ?y . ?y ex:dependsOn ?x }
```

More on the page [Rules and Datalog](../families/rules.md).

Next: [Is it complete?](validation.md)
