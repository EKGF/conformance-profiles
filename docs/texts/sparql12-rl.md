A **draft** language for rules on RDF data, with a look like SPARQL:

```text
RULE { ?s ex:employs ?p } WHERE { ?p ex:worksFor ?s }
```

*If somebody works for a shop, then the shop employs that person.* A rule can use its own results, and also use "not", calculations, counts and sums. For "not" and for counts the rules must fit in layers, so that each layer is finished before the next one reads it.

It has nothing to do with OWL 2 RL ([`owl2-rl`](../profiles/owl/owl2-rl.md)). It is also not a part of SHACL 1.2, which has rules of its own: [`shacl12-inference-rules`](../profiles/shacl/shacl12-inference-rules.md). More on the page [Rules and Datalog](../families/rules.md).
