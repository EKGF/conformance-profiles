A fact in RDF has a subject, a property and a value. In Datalog a fact can have any number of places. *Lorry 7 goes from the mill to the bakery on Monday* is one fact with four:

```prolog
trip(lorry7, mill, bakery, monday).
```

The number of places is the **arity**, and "n-ary" means that it can be any number. A product for RDF alone needs an extra node for such a fact, with a property for each place.

This is not a level but an extra that goes with any level. Some products only read such facts in the condition of a rule, and can't conclude them. So a claim must say which of the two it means.

See the page [Rules and Datalog](../families/rules.md).
