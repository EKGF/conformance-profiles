The **draft** of the JSON format for the answers of `SELECT` and `ASK` queries. It adds two things to [`sparql11-results-json`](../profiles/sparql/sparql11-results-json.md): a way to write a triple term, a fact used as a value, and the direction of a text.

A program that only knows version 1.1 may not understand those two. Answers without them look the same as before. More on the page [SPARQL](../families/sparql.md).
