The **draft** of SPARQL 1.2 RL has two conditions for a set of rules. This is the second. It looks at all rules together: they must fit in layers, so that each layer is finished before the next one reads it.

*Who has no debts gets credit. Who gets credit has debts.* These two rules go round in a circle through the word "no". There is no order in which they can be finished, so they have no layers, and the draft doesn't say what their results are. The same holds for a circle through a count or a sum. A circle without them is allowed.

Rules with this profile are also [`sparql12-rl-well-formed`](../profiles/rules/sparql12-rl-well-formed.md), so the draft defines their results. More on the page [Rules and Datalog](../families/rules.md).
