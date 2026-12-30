PROF is a vocabulary for exactly what this site has: profiles. It says which standard a profile is based on, and which files belong to it, such as the text, a schema or tests.

```turtle
ex:our-catalogue-rules a prof:Profile ;
    prof:isProfileOf ex:dcat ;
    prof:hasToken "our-catalogue-rules"^^xsd:token .
```

The [data behind this list](https://ekgf.org/conformance-profiles/list/) is written with it. One rule is useful to remember: data that conforms to a profile must also conform to everything that it is a profile of.

PROF is a Note of W3C of 18 December 2019, and not a standard. The text announces SHACL shapes to test descriptions, but has an open issue about them.

More on the page [Shared vocabularies](../families/vocabularies.md).
