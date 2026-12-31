Turtle is the format for RDF that people read and write most easily:

```turtle
@prefix ex: <http://example.org/> .
ex:harbour ex:owns ex:quayside ; ex:name "Harbour Property" .
```

It holds one graph. For several graphs in one file there is [`rdf11-trig`](../profiles/rdf/rdf11-trig.md). For large files, where speed matters more than reading, there is [`rdf11-n-triples`](../profiles/rdf/rdf11-n-triples.md).

Reading and writing are two abilities. Say in a claim which ones a product has. More on the page [RDF and its formats](../families/rdf.md).
