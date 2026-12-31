JSON is the format that most programs on the Web use. JSON-LD adds a small part, the **context**, that says what the words in it mean. Then the same file is ordinary JSON for one program and RDF for another.

```json
{
  "@context": { "@vocab": "http://example.org/" },
  "@id": "http://example.org/quayside",
  "name": "Quayside House Ltd"
}
```

A context can also be on another website. Then a program has to fetch it, and the meaning of your file depends on that site.

This profile is about the format. For the operations on it, see [`json-ld11-api`](../profiles/rdf/json-ld11-api.md). More on the page [RDF and its formats](../families/rdf.md).
