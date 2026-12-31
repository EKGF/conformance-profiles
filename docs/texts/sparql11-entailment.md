Normally SPARQL finds only the facts that are in the data. This profile says how a query can also use facts that *follow*, for example that M-20417 is a loan because it is a mortgage loan.

It describes several ways of reasoning, called **regimes**: RDF, RDFS, datatypes, OWL 2 with either of its two meanings, and rules in RIF. A claim or a test has to name the regime, for example *`sparql11-entailment` with [`rdfs`](../profiles/rdfs/rdfs.md)*. More on the page [SPARQL](../families/sparql.md).
