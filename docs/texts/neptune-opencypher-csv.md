CSV files are simple tables. The database Amazon Neptune can load a graph from them, with special words in the headers, such as `:ID` and `:START_ID`.

The name is from Amazon. The openCypher project itself defines no CSV format. The headers look like those of [`neo4j-import-csv`](../profiles/property-graphs/neo4j-import-csv.md), but don't count on the files being the same. The same product has a second CSV format: [`neptune-gremlin-csv`](../profiles/property-graphs/neptune-gremlin-csv.md). More on the page [Property graphs](../families/property-graphs.md).
