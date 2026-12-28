TriG is Turtle for several graphs in one file. Each graph has a name and stands between braces:

```trig
@prefix ex: <http://example.org/> .
ex:staffList { ex:ada ex:worksFor ex:bakery . }
```

Use it to keep facts from different sources apart. The version with one line per fact is [`rdf11-n-quads`](../profiles/rdf/rdf11-n-quads.md). More on the page [RDF and its formats](../families/rdf.md).
