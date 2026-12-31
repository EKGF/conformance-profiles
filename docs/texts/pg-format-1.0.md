A short text form for property graphs, one node or edge on a line:

```text
harbour :Company name:"Harbour Property"
quayside :Company name:"Quayside House Ltd"
harbour -> quayside :OWNS since:2021
```

Its specification also describes a model of a property graph that is meant to be wide enough for the common databases. It has two sister formats in JSON: [`pg-json-1.0`](../profiles/property-graphs/pg-json-1.0.md) and [`pg-jsonl-1.0`](../profiles/property-graphs/pg-jsonl-1.0.md).

It is the work of two authors, from September 2024, with an open set of tests. More on the page [Property graphs](../families/property-graphs.md).
