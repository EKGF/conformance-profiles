At this level a rule may use its own result. That is called **recursion**. With it you can follow a chain of any length:

```prolog
dependsOn(X, Y) :- supplies(Y, X).
dependsOn(X, Z) :- dependsOn(X, Y), dependsOn(Y, Z).
```

There is no "not". The answer is always the same, whatever the order of the rules, and the program always comes to an end. The next level is [`datalog-stratified`](../profiles/rules/datalog-stratified.md).

Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../families/rules.md).
