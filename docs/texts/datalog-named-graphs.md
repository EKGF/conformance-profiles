RDF can keep facts in separate, named collections: **named graphs**. A company can have one for each supplier. With this extra, a rule says in which graph it looks, and in which graph its result goes: *if the graph of the mill says that a delivery left, put it in the graph with open deliveries.*

Often the name of the graph can also be unknown. Then the rule finds out which graph has the fact.

This is not a level but an extra that goes with any level. Datalog has no standard, and this extra has none either. So a claim or test must say what a rule without a graph reads: only the facts outside all named graphs, or everything together.

See the page [Rules and Datalog](../families/rules.md).
