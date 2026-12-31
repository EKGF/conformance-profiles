This level adds "not". The rule below says that a company is outside the group if Harbour Holding doesn't control it:

```prolog
outside(X) :- company(X), not controls(harbourHolding, X).
```

The program has to know *everything* about control before it can say "not". So it works in layers (**strata**): first who controls whom, then who is outside the group. If the rules can't be put in layers, such as *A if not A*, the program should refuse them.

The next level is [`datalog-stratified-aggregates`](../profiles/rules/datalog-stratified-aggregates.md). Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../families/rules.md).
