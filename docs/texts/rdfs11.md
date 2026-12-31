This is [`rdfs`](../profiles/rdfs/rdfs.md) as the standard RDF 1.1 defines it: which facts follow from classes, subclasses, properties, domains and ranges.

An example. Given are *every mortgage loan is a loan* and *M-20417 is a mortgage loan*. Then *M-20417 is a loan* follows.

Two details for a claim:

- **Datatypes.** Only two are required: plain text, and text with a language. Name the others that your product knows.
- **The endless list.** RDFS has an endless number of facts about the words `rdf:_1`, `rdf:_2` and so on. No product lists them all. Say what yours does.

More on the page [RDFS and what follows](../families/rdfs.md).
