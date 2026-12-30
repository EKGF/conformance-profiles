// The languages for property graphs, by who decides about them.
#import "style.typ": map, sheet

#let page = "/families/property-graphs/"
#let property-graph-world(theme, vertical: false) = sheet(theme, map(
  theme,
  (name: [Property \ graphs], words: [Connections with \ details of their own], to: page),
  (
    (title: [Standards of ISO and IEC], cards: (
      (name: "GQL", words: [A language of its own], state: "standard", to: page + "#the-two-standards"),
      (name: "SQL/PGQ", words: [Graphs in SQL tables], state: "standard", to: page + "#the-two-standards"),
    )),
    (title: [Open to everyone, no standard], cards: (
      (name: "openCypher", words: [Patterns that you draw], state: "community", to: page + "#opencypher-and-neo4js-cypher"),
      (name: "Gremlin", words: [A walk, step by step], state: "community", to: page + "#gremlin"),
    )),
    (title: [Languages of products], cards: (
      (name: "Cypher", words: [Neo4j], state: "product", to: page + "#opencypher-and-neo4js-cypher"),
      (name: "PGQL", words: [Oracle], state: "product", to: page + "#languages-of-products"),
      (name: "GSQL", words: [TigerGraph], state: "product", to: page + "#languages-of-products"),
    )),
  ),
  vertical: vertical,
))
