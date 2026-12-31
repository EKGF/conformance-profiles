---
title: "Facts that travel"
parent: Start here
nav_order: 1
permalink: /start/facts/
description: "Step 1: from an email to a sketch to facts that a computer can read, and what RDF has to do with it."
---

# Facts that travel

*Step 1 of 6. The standard: RDF.*

It starts with an email from the account manager.

> Harbour Holding called. They can't make this month's payments and ask for three months. Mind you, it's more than the holding: Harbour Property is theirs, and I believe the company that has Quayside House is under that. Harbour Logistics is theirs too. They also have a share in the Marina Hotel, but they don't run it. We have loans with most of these.

## First, the key points

Somebody looks things up and makes a list.

- Harbour Holding owns most of Harbour Property and of Harbour Logistics.
- Harbour Property owns most of Quayside House Ltd.
- Harbour Holding owns a part of Marina Hotel Ltd, but less than half.
- Mortgages: €12 million to Quayside House Ltd and €8 million to Harbour Property.
- Business loans: €5 million to Harbour Logistics and €3 million to Marina Hotel Ltd.

## Then, a sketch

In the meeting, somebody draws it on the whiteboard.

![A sketch. Harbour Holding owns most of Harbour Property, which borrowed 8 million euros, and most of Harbour Logistics, which borrowed 5 million. Harbour Property owns most of Quayside House Ltd, which borrowed 12 million. Harbour Holding owns a part of Marina Hotel Ltd, which borrowed 3 million.](../diagrams/loan-sketch-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![A sketch. Harbour Holding owns most of Harbour Property, which borrowed 8 million euros, and most of Harbour Logistics, which borrowed 5 million. Harbour Property owns most of Quayside House Ltd, which borrowed 12 million. Harbour Holding owns a part of Marina Hotel Ltd, which borrowed 3 million.](../diagrams/loan-sketch-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![A sketch. Harbour Holding owns most of Harbour Property, which borrowed 8 million euros, and most of Harbour Logistics, which borrowed 5 million. Harbour Property owns most of Quayside House Ltd, which borrowed 12 million. Harbour Holding owns a part of Marina Hotel Ltd, which borrowed 3 million.](../diagrams/loan-sketch-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![A sketch. Harbour Holding owns most of Harbour Property, which borrowed 8 million euros, and most of Harbour Logistics, which borrowed 5 million. Harbour Property owns most of Quayside House Ltd, which borrowed 12 million. Harbour Holding owns a part of Marina Hotel Ltd, which borrowed 3 million.](../diagrams/loan-sketch-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

Now everyone sees it. If you search the systems for "Harbour", you find €13 million. The largest loan is not among them, because that company has another name.

You have just made a **graph**: things, and the connections between them. That is all the word means here.

## Now for a computer

A computer can't do much with a photo of a whiteboard. **RDF** is a way to write down the same sketch so that programs can read it. It needs two ideas.

**1. Every arrow is a fact with three parts.**

| Who or what | Connection | Who or what |
| --- | --- | --- |
| Harbour Holding | owns most of | Harbour Property |
| Harbour Property | owns most of | Quayside House Ltd |
| Loan M-20417 | has as borrower | Quayside House Ltd |

**2. Everything has an identifier that is unique in the whole world.** The two systems each have a customer 1003, and those are different companies. In RDF an identifier looks like a web address:

`https://id.example.org/company/1003`

It starts with a domain that belongs to somebody, here `example.org`. Only they hand out identifiers there, so nobody else has the same one by accident. The name, *Quayside House Ltd*, is just a fact about the company. Names change, and two companies can have the same one. The identifier stays.

Now the facts of the mortgage system, the loan system and the company register can go together, and they fit. Nobody had to design one big table for all three first.

> [!NOTE]
> They fit only if all three use the same identifier for the same company. Finding out which customers are the same company is real work, and RDF doesn't do it for you. But you do it once, and the result is a fact like all others.

## What you know now

- A **graph** is a set of things and the connections between them.
- A **fact** has three parts. In RDF it is called a **triple**.
- An **identifier** says which thing you mean, everywhere. In RDF it is called an **IRI**.

## For the curious

This is the sketch in the format **Turtle**, with the buildings that the mortgages are on. The first lines make the identifiers shorter: `company:1003` is short for `https://id.example.org/company/1003`.

```turtle
@prefix ex:       <https://id.example.org/def/> .
@prefix company:  <https://id.example.org/company/> .
@prefix loan:     <https://id.example.org/loan/> .
@prefix building: <https://id.example.org/building/> .

# From the company register. "a" means "is a".
company:1001 a ex:Company ; ex:name "Harbour Holding" ;
    ex:ownsMostOf company:1002 , company:1004 ;
    ex:ownsPartOf company:1005 .
company:1002 a ex:Company ; ex:name "Harbour Property" ;
    ex:ownsMostOf company:1003 .
company:1003 a ex:Company ; ex:name "Quayside House Ltd" .
company:1004 a ex:Company ; ex:name "Harbour Logistics" .
company:1005 a ex:Company ; ex:name "Marina Hotel Ltd" .

# From the mortgage system. Amounts are in euros.
loan:M-20417 a ex:Mortgage ; ex:amount 12000000 ;
    ex:borrower company:1003 ; ex:mortgageOn building:77 .
loan:M-20981 a ex:Mortgage ; ex:amount 8000000 ;
    ex:borrower company:1002 ; ex:mortgageOn building:78 .
building:77 ex:name "Quayside House" ; ex:value 15000000 .
building:78 ex:name "North Warehouse" .

# From the system for business loans.
loan:C-0093 a ex:BusinessLoan ; ex:amount 5000000 ;
    ex:borrower company:1004 ; ex:mortgageOn building:77 .
loan:C-0107 a ex:BusinessLoan ; ex:amount 3000000 ;
    ex:borrower company:1005 .
```

More on the page [RDF and its formats](../families/rdf.md).

Next: [What the words mean](meaning.md).
