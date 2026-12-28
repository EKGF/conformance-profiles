Plain Datalog only combines names that are there already. Sometimes a rule needs a new thing: *each customer with an order gets one file*. The file has no name yet, so the rule makes one from the customer.

The important part is that the same customer always gives the same file, however often the rule runs and whichever rule asks. A **Skolem term** is such a name that is made from other terms, after the logician Thoralf Skolem. In RDF, the new thing is often a blank node.

This is not a level but an extra that goes with any level. Take care: with recursion, new things can lead to more new things without an end.

The draft of [`sparql12-rl`](../profiles/rules/sparql12-rl.md) can make new blank nodes too. There, each solution of a rule gives another one, and two rules never share one.

See the page [Rules and Datalog](../families/rules.md).
