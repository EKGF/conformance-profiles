---
title: "The answer"
parent: Start here
nav_order: 5
permalink: /start/questions/
description: "Step 5: one question to all facts together, the answer for the risk committee, and a surprise."
---

# The answer

*Step 5 of 6. The standard: SPARQL.*

Now everything is ready for the question of the committee: **which loans do we have with companies that Harbour Holding controls, and what is our security?**

## A pattern with gaps

In **SPARQL** you ask a question by describing a piece of the graph and leaving gaps:

- *something* is a loan
- its borrower is *some company*
- Harbour Holding controls that company
- and if there is a mortgage, it is on *some building*

The program looks for every place in the graph where the pattern fits, and fills in the gaps:

| Loan | Borrower | Amount | Mortgage on |
| --- | --- | --- | --- |
| M-20417 | Quayside House Ltd | €12 million | Quayside House |
| M-20981 | Harbour Property | €8 million | North Warehouse |
| C-0093 | Harbour Logistics | €5 million | Quayside House |

Together that is **€25 million**, and not the €13 million that you find when you search for "Harbour".

## And a surprise

Look at the last column. Quayside House is there twice.

The mortgage department sees a loan of €12 million on a building worth €15 million. That looks safe. The department for business loans sees €5 million on a building worth €15 million. That looks very safe. But it is the same building, and together the loans are €17 million.

Each department was right about its own loan. Only when the facts came together could anyone see the problem.

## Is that our total risk exposure?

Not yet. €25 million is what we have lent. The bank can lose money on the group in other ways too: a credit line that they haven't used yet, or a guarantee that we gave for one of the companies.

Those are usually in other systems again. But you don't have to start over. You add their facts to the graph, and you write down that a loan, a credit line and a guarantee are all a kind of *exposure*, as in [step 2](meaning.md). The rules about control stay the same. The question hardly changes: it asks for exposures where it now asks for loans.

## Look what was needed

No system had this answer. It came from all steps together:

1. The facts of three sources fitted together. *RDF*
2. Mortgages and business loans both counted as loans. *RDFS*
3. Quayside House Ltd turned out to belong to the group. *Rules*
4. We knew before the meeting that the value of one building was missing. *SHACL*
5. One question brought it together. *SPARQL*

And next month, with new facts, you ask the same question again.

## Also for changes, and for other programs

With SPARQL you can also change the data, and get new RDF as the answer instead of a table. That is another way to transform facts. And it says how a program sends its question over the Web. So a program can ask databases of different makers in the same way.

## What you know now

- A question in SPARQL is a pattern with gaps.
- The answer can use facts that somebody entered, and facts that a program derived.

## For the curious

```sparql
PREFIX ex:      <https://id.example.org/def/>
PREFIX company: <https://id.example.org/company/>

SELECT ?loan ?borrowerName ?amount ?buildingName
WHERE {
  ?loan a ex:Loan ;
        ex:borrower ?borrower ;
        ex:amount   ?amount .
  company:1001 ex:controls ?borrower .
  ?borrower ex:name ?borrowerName .
  OPTIONAL { ?loan ex:mortgageOn ?building . ?building ex:name ?buildingName }
}
ORDER BY DESC(?amount)
```

`OPTIONAL` means: also show the loan if there is no mortgage. A loan to Harbour Holding itself would need one more line, but it has none.

More on the page [SPARQL](../families/sparql.md).

Next: [Share it, and choose](share.md).
