---
title: "Is it complete?"
parent: Start here
nav_order: 4
permalink: /start/validation/
description: "Step 4: how to find out what is missing before the committee does."
---

# Is it complete?

*Step 4 of 6. The standard: SHACL.*

The first thing the committee will ask is: *and what is our security worth?* For that, every building with a mortgage on it needs a value. Quayside House has one: €15 million. The North Warehouse doesn't. It got lost when the two banks merged their systems.

It is better to find that out now than at two o'clock.

## Say what the data must look like

With **SHACL** you describe what must be there: *every building with a mortgage on it has a value*. Such a description is called a **shape**. A program compares the data with it and makes a report:

| Where | What is wrong |
| --- | --- |
| North Warehouse | A building with a mortgage on it needs a value |

This is called **validation**. The report is more than "wrong": it says *what* is wrong, and *where*. So you can send it to the person who can fix it.

## Didn't we do that in step 2?

It looks like it, but it is something else. Suppose the ontology says that every building has a value, and the North Warehouse has none in the data.

- **OWL** says: *then it has one, and we don't know it yet.*
- **SHACL** says: *then something is missing here.*

Both are right. Of course the warehouse is worth something. But the bank needs the number. OWL is about how the world is. SHACL is about what your data must have.

## In which order?

Usually you first derive, and then validate. Then the check also sees the new facts. For example, a check of all companies that the group controls can only work after [step 3](rules.md).

## What you know now

- To **validate** is to compare the data with a description of what it must look like.
- The description is a **shape**, and the result is a report.
- OWL says what things are. SHACL says what your data must have.

## For the curious

```turtle
@prefix ex: <https://id.example.org/def/> .
@prefix sh: <http://www.w3.org/ns/shacl#> .

ex:SecurityShape a sh:NodeShape ;
    sh:targetObjectsOf ex:mortgageOn ;   # for everything that a mortgage is on
    sh:property [
        sh:path     ex:value ;
        sh:minCount 1 ;                  # at least one
        sh:message  "A building with a mortgage on it needs a value." ] .
```

More on the page [SHACL](../families/shacl.md).

Next: [The answer](questions.md).
