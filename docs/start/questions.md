---
title: "The answer"
parent: Start here
nav_order: 5
permalink: /start/questions/
description: "Step 5: one question to all facts together, and the answer that the mill needs."
---

# The answer

*Step 5 of 6. The standard: SPARQL.*

Now everything is ready for the question of the mill: **which shops depend on us, and what is their phone number?**

## A pattern with gaps

In **SPARQL** you ask a question by drawing a piece of the graph and leaving gaps:

- *something* is a shop
- that *something* depends on the mill
- and if there is one, its phone number is *something else*

The program looks for every place in the graph where the pattern fits, and fills in the gaps:

| Shop | Phone |
| --- | --- |
| The bakery | 555 0123 |
| The kiosk | *unknown* |

That is the answer. The bakery gets a call. Somebody has to walk to the kiosk, and we knew that already from step 4.

## Look what was needed

No list had this answer. It came from all steps together:

1. The facts of the mill, the wholesaler and the bakery fitted together. *RDF*
2. The program knew that a bakery is a shop. *RDFS*
3. It found the way from the mill to the shops. *Rules*
4. We knew that a phone number was missing. *SHACL*
5. One question brought it together. *SPARQL*

## Also for changes, and for other programs

With SPARQL you can also change the data, and get new RDF as the answer instead of a table. That is another way to transform facts. And it says how a program sends its question over the Web. So a program can ask databases of different makers in the same way.

## What you know now

- A question in SPARQL is a pattern with gaps.
- The answer can use facts that somebody typed, and facts that a program derived.

## For the curious

```sparql
PREFIX ex: <http://example.org/>

SELECT ?shop ?phone
WHERE {
  ?shop a ex:Shop ;
        ex:dependsOn ex:mill .
  OPTIONAL { ?shop ex:phone ?phone }
}
ORDER BY ?shop
```

`OPTIONAL` means: also show the shop if there is no phone number.

More on the page [SPARQL](../families/sparql.md).

Next: [Share it, and choose](share.md).
