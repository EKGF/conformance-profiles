If the checks of [`shacl10-core`](../profiles/shacl/shacl10-core.md) are not enough, you can write your own as a SPARQL query. This profile is the second part of the standard SHACL of 2017. It has everything of Core, and adds:

- a check in a shape, written as a query
- new kinds of checks, with a name and parameters, that others can use again.

A product needs a query engine for it. That's why some products have only Core. More on the page [SHACL](../families/shacl.md).
