The simplest level of Datalog: rules of the type *if this and this, then that*, where no rule uses its own result, not even through other rules.

```prolog
colleague(X, Y) :- worksFor(X, S), worksFor(Y, S).
```

Every query of this sort can also be written in ordinary SQL. Use this level for a product that can't handle recursion. The next level is [`datalog-positive`](../profiles/rules/datalog-positive.md).

Datalog has no standard. This list describes levels. See the page [Rules and Datalog](../families/rules.md).
