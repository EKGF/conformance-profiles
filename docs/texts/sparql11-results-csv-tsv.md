Two simple formats for the table that a `SELECT` query gives. **CSV** separates the columns with commas, and **TSV** with tabs. Spreadsheets read both.

Take care with CSV: it keeps only the text of a value. You can no longer see if something was a name, a number or a text, or in which language. TSV does keep that. To pass answers on to a program, [`sparql11-results-json`](../profiles/sparql/sparql11-results-json.md) is often the better choice. More on the page [SPARQL](../families/sparql.md).
