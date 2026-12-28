openCypher is a free specification of a query language for property graphs. Neo4j made the language Cypher, and opened this specification so that others could use it too.

```text
MATCH (p:Person)-[:WORKS_FOR]->(s:Shop) RETURN p.name, s.name
```

Version 9, of 15 March 2018, is a complete reference, and it has a large set of open tests. It is a community specification, not a standard. For the standard, see [`gql-2024`](../profiles/property-graphs/gql-2024.md). For the language of Neo4j's own product, see [`neo4j-cypher-25`](../profiles/property-graphs/neo4j-cypher-25.md). More on the page [Property graphs](../families/property-graphs.md).
