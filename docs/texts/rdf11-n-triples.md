The simplest format for RDF: one fact on each line, all names written in full.

```text
<http://example.org/harbour> <http://example.org/owns> <http://example.org/quayside> .
```

The files are long, but very easy for a program. You can split them, join them, and read them line by line. Every N-Triples file is also a Turtle file. For more than one graph there is [`rdf11-n-quads`](../profiles/rdf/rdf11-n-quads.md). More on the page [RDF and its formats](../families/rdf.md).
