RDF can keep facts in separate, named collections: **named graphs**. A bank can have one for each of its systems. With this extra, a rule says in which graph it looks, and in which graph its result goes: *if the graph of the mortgage system says that a payment is late, put the loan in the graph with loans to watch.*

Often the name of the graph can also be unknown. Then the rule finds out which graph has the fact.

This is not a level but an extra that goes with any level. Datalog has no standard, and this extra has none either. So a claim or test must say what a rule without a graph reads: only the facts outside all named graphs, or everything together.

See the page [Rules and Datalog](../families/rules.md).
