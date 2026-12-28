Textbooks write Datalog in the style of the language Prolog, and many products do too:

```prolog
dependsOn(X, Z) :- dependsOn(X, Y), supplies(Z, Y).
```

`:-` is "if", a comma is "and", a name with a capital is a variable, and a dot ends the rule. This profile is only about writing rules in that way. What the rules can contain is said by a level, such as [`datalog-positive`](../profiles/rules/datalog-positive.md).

There is no standard, and each product differs a little: in the word for "not", in calculations and in the names that it allows. So the name alone doesn't say which text is right. The exact form is being written, together with tests for Datalog. Until it is published, this profile stays a draft without a specification.

See the page [Rules and Datalog](../families/rules.md).
