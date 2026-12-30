// The levels of meaning. An arrow means "adds to".
#import "network.typ": network
#import "style.typ": sheet

#let steps-of-meaning(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      "rdfs": (at: (0, 0), name: "RDFS", words: [Classes, properties, domain and range], to: "/rdfs/"),
      "rdf-entailment": (at: at((1, 0), (0, 1)), name: "RDF", words: [The meaning of a few words of RDF], to: "/rdf-entailment/"),
      "simple-entailment": (at: at((2, 0), (0, 2)), name: "Simple", words: [What the graph says, no more], to: "/simple-entailment/"),
      "d-entailment": (at: at((1, 1), (0, 3)), name: "D", words: [The values of datatypes], to: "/d-entailment/"),
    ),
    (
      (from: "rdfs", to: "rdf-entailment"),
      (from: "rdf-entailment", to: "simple-entailment"),
      (from: "d-entailment", to: "simple-entailment", via: at(((2, 1),), ())),
    ),
    width: at(230pt, 290pt), height: at(82pt, auto), spacing: at((50pt, 18pt), (0pt, 26pt)),
  )
})
