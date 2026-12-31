PROV-O says where something came from. It has three basic ideas: a **thing** (an *entity*), an **activity** that made or used it, and an **agent** who was responsible.

```turtle
ex:group-loans-2026 a prov:Entity ;
    prov:wasGeneratedBy ex:monthly-run ;
    prov:wasAttributedTo ex:ada .
```

It is the PROV model written for RDF and OWL. The text says which of its parts count, but has no list of conditions for data. Whether a description of an origin makes sense is the subject of another profile: [`prov-constraints`](../profiles/vocabularies/prov-constraints.md).

More on the page [Shared vocabularies](../families/vocabularies.md).
