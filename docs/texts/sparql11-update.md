With this language you change RDF data: add facts, delete them, or replace them by a pattern. You can also load a file, or empty a whole graph.

```sparql
PREFIX ex: <http://example.org/>
DELETE { ?p ex:worksFor ex:bakery }
INSERT { ?p ex:worksFor ex:mill }
WHERE  { ?p ex:worksFor ex:bakery }
```

It uses the patterns of [`sparql11-query`](../profiles/sparql/sparql11-query.md), so a product needs both. A product that only reads can leave Update out. More on the page [SPARQL](../families/sparql.md).
