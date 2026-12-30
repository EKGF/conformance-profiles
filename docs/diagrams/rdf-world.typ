// The standards that are built on RDF, by the question that they answer.
#import "style.typ": map, sheet

#let rdf-world(theme, vertical: false) = sheet(theme, map(
  theme,
  (name: "RDF", words: [Facts, and the \ files to share them], to: "/families/rdf/"),
  (
    (title: [What do the words mean?], arrow: true, cards: (
      (name: "RDFS", words: [Simple vocabularies], state: "standard", to: "/families/rdfs/"),
      (name: "OWL 2", words: [Precise vocabularies], state: "standard", to: "/families/owl/"),
    )),
    (title: [How do I find and change facts?], cards: (
      (name: "SPARQL", words: [Questions to the data, and changes in it], state: "standard", to: "/families/sparql/"),
    )),
    (title: [Is my data complete and correct?], cards: (
      (name: "SHACL", words: [Validation, and a report of what is wrong], state: "standard", to: "/families/shacl/"),
    )),
    (title: [What follows, by rules of my own?], cards: (
      (name: "SPARQL 1.2 RL", words: [Rules on the data], state: "draft", to: "/families/rules/#sparql-12-rl"),
      (name: "Notation3", words: [Rules in the data], state: "community", to: "/families/n3/"),
    )),
  ),
  vertical: vertical,
))
