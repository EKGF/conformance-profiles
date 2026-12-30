---
title: "Is it complete?"
parent: Start here
nav_order: 4
permalink: /start/validation/
description: "Step 4: how to find out what is missing before you need it."
---

# Is it complete?

*Step 4 of 6. The standard: SHACL.*

We know which shops to warn. Now somebody has to call them. The bakery has a phone number in the data. The kiosk doesn't.

It is better to find that out now than when the flour is bad.

## Say what the data must look like

With **SHACL** you describe what must be there: *every shop has a phone number*. Such a description is called a **shape**. A program compares the data with it and makes a report:

| Where | What is wrong |
| --- | --- |
| The kiosk | A shop needs a phone number |

This is called **validation**. The report is more than "wrong": it says *what* is wrong, and *where*.

## Didn't we do that in step 2?

It looks like it, but it is something else. Suppose the ontology says that every shop has a phone number, and the kiosk has none in the data.

- **OWL** says: *then it has one, and we don't know it yet.*
- **SHACL** says: *then something is missing here.*

OWL is about how the world is. SHACL is about what your data must have. Both are right, and they answer different questions.

## In which order?

In the data the bakery is only called a *bakery*. A check of all shops must know that it is a shop too. SHACL uses *"is a kind of"* from step 2 for this. For other facts that follow, you first derive and then validate. Then the check also sees the new facts.

## What you know now

- To **validate** is to compare the data with a description of what it must look like.
- The description is a **shape**, and the result is a report.
- OWL says what things are. SHACL says what your data must have.

## For the curious

```turtle
@prefix ex: <http://example.org/> .
@prefix sh: <http://www.w3.org/ns/shacl#> .

ex:ShopShape a sh:NodeShape ;
    sh:targetClass ex:Shop ;         # for every shop
    sh:property [
        sh:path     ex:phone ;
        sh:minCount 1 ;              # at least one
        sh:message  "A shop needs a phone number." ] .
```

More on the page [SHACL](../families/shacl.md).

Next: [The answer](questions.md).
