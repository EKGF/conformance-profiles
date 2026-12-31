Gremlin is a language for property graphs from the open-source project Apache TinkerPop. You describe a walk through the graph, step by step:

```text
g.V().has('name', 'Harbour Property').out('OWNS').values('name')
```

This is the current line. The older one is [`gremlin-3.7`](../profiles/property-graphs/gremlin-3.7.md), and [`gremlin-4.0`](../profiles/property-graphs/gremlin-4.0.md) is being prepared.

There is no specification apart from the project's documentation and tests. The project asks makers of databases to run those tests. Some only count if a database has a certain ability, such as several values for one property. A claim should name those abilities. More on the page [Property graphs](../families/property-graphs.md).
