This level adds "not". The rule below says that a shop is safe if it doesn't depend on the mill:

```prolog
safe(X) :- shop(X), not dependsOn(X, mill).
```

The program has to know *all* dependencies before it can say "not". So it works in layers (**strata**): first the dependencies, then what is safe. If the rules can't be put in layers, such as *A if not A*, the program should refuse them.

The next level is [`datalog-stratified-aggregates`](../profiles/rules/datalog-stratified-aggregates.md). Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../families/rules.md).
