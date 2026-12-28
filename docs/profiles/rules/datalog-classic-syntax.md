---
title: "Classic syntax for Datalog"
nav_order: 15
permalink: /datalog-classic-syntax/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/datalog-classic-syntax"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# Classic syntax for Datalog

Textbooks write Datalog in the style of the language Prolog, and many products do too:

```prolog
dependsOn(X, Z) :- dependsOn(X, Y), supplies(Z, Y).
```

`:-` is "if", a comma is "and", a name with a capital is a variable, and a dot ends the rule. This profile is only about writing rules in that way. What the rules can contain is said by a level, such as [`datalog-positive`](datalog-positive.md).

There is no standard, and each product differs a little: in the word for "not", in calculations and in the names that it allows. So the name alone doesn't say which text is right. The exact form is being written, together with tests for Datalog. Until it is published, this profile stays a draft without a specification.

See the page [Rules and Datalog](../../families/rules.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Rules as text in the style of Prolog, such as p(X) :- q(X, Y). A way to write rules, and not a level. |
| **Token** | `datalog-classic-syntax` |
| **Address** | `https://ekgf.org/conformance-profiles/datalog-classic-syntax` |
| **Family** | [Rules and Datalog](../../families/rules.md) |
| **Group** | [Datalog](../../terms.md#group-datalog) |
| **Status** | [no standard](../../terms.md#no-standard) |
| **Token is** | [draft](../../terms.md#draft) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
