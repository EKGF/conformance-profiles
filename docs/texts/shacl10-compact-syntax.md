Shapes in Turtle are long. This is a shorter way to write them:

```text
shape ex:LoanShape -> ex:Loan {
    ex:amount xsd:integer [1..1] .
}
```

*Every loan has exactly one amount, which is a whole number.* It covers a part of [`shacl10-core`](../profiles/shacl/shacl10-core.md). A tool can translate it to ordinary shapes.

It is a draft of a community, not a standard. A new version for SHACL 1.2 was planned, but on 28 December 2026 the working group's page lists it as abandoned. More on the page [SHACL](../families/shacl.md).
