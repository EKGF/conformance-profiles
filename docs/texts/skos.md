SKOS is for lists of terms: a thesaurus, a classification, the menu of a website. A term is a **concept**. It can have names in many languages, a broader and a narrower concept, and a definition.

```turtle
ex:commercial-mortgage-loan a skos:Concept ;
    skos:prefLabel "commercial mortgage loan"@en ;
    skos:broader ex:mortgage-loan .
```

The text says openly that it "does not define a formal notion of conformance". But it does say when data contradicts SKOS. For example:

- A concept has at most one preferred name in each language.
- Something can't be both a concept and a list of concepts.
- Two concepts can't be both *related* and *broader*, also not through other concepts.

So a claim for this profile means: *the data has no such contradiction*. SKOS does not say that a broader concept is a class. "Commercial mortgage loan" is narrower than "mortgage loan", and nothing else follows from it.

More on the page [Shared vocabularies](../families/vocabularies.md).
