With this language you change RDF data: add facts, delete them, or replace them by a pattern. You can also load a file, or empty a whole graph.

```sparql
PREFIX ex: <http://example.org/>
DELETE { ?x ex:owns ex:quayside }
INSERT { ex:newOwner ex:owns ex:quayside }
WHERE  { ?x ex:owns ex:quayside }
```

It uses the patterns of [`sparql11-query`](../profiles/sparql/sparql11-query.md), so a product needs both. A product that only reads can leave Update out. More on the page [SPARQL](../families/sparql.md).
