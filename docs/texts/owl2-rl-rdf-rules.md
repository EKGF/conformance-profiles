The specification of OWL 2 RL has a list of ready-made rules on RDF triples. This is what a product mostly has if it "supports OWL RL".

An example of such a rule: if *x is the same as y*, and *x works for z*, then *y works for z*.

The rules work on any RDF graph. What they find is right under [`owl2-rdf-based-semantics`](../profiles/owl/owl2-rdf-based-semantics.md). For ontologies of size [`owl2-rl`](../profiles/owl/owl2-rl.md) they find all facts of certain simple forms. For other data they can miss conclusions.

They don't give everything of RDFS. For that, see [`owl2-rl-rdf-rules-rdfs`](../profiles/owl/owl2-rl-rdf-rules-rdfs.md). More on the page [OWL 2](../families/owl.md).
