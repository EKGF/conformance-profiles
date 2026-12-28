The **draft** of SPARQL 1.2 RL has two conditions for a set of rules. This is the first. It looks at each rule alone: a variable must get its value before the rule uses it.

```text
RULE { ?p ex:pays ?price } WHERE { ?p ex:buys ?thing }
```

This rule is written correctly, but nothing says what `?price` is. So it isn't well-formed, and the draft doesn't say what its results are.

The second condition is [`sparql12-rl-stratified`](../profiles/rules/sparql12-rl-stratified.md). The language itself is [`sparql12-rl`](../profiles/rules/sparql12-rl.md). More on the page [Rules and Datalog](../families/rules.md).
