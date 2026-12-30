// The way that data often goes in the RDF world. Every standard has a link of its own.
#import "network.typ": network
#import "style.typ": sheet

#let data-route(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      write: (at: at((0, 1), (0, 1)), name: "Write facts", words: link("/families/rdf/")[RDF]),
      mean: (at: at((1, 0), (0, 2)), name: "Say what words mean",
        words: [#link("/families/rdfs/")[RDFS], #link("/families/owl/")[OWL 2]]),
      derive: (at: at((2, 0), (0, 3)), name: "Derive facts",
        words: [#link("/families/rdfs/")[RDFS], #link("/families/owl/")[OWL 2], \ #link("/families/rules/#sparql-12-rl")[SPARQL RL]]),
      check: (at: at((1, 2), (0, 0)), name: "Validate facts", words: link("/families/shacl/")[SHACL]),
      transform: (at: at((2, 2), (1, 0)), name: "Transform facts",
        words: [#link("/families/sparql/")[SPARQL], \ #link("/families/rules/#sparql-12-rl")[SPARQL RL]]),
      ask: (at: at((3, 1), (1, 3)), name: "Ask questions", words: link("/families/sparql/")[SPARQL]),
    ),
    (
      (from: "write", to: "mean", via: at(((0, 0),), ())),
      (from: "mean", to: "derive"),
      (from: "write", to: "check", via: at(((0, 2),), ())),
      (from: "check", to: "transform"),
      (from: "transform", to: "ask", via: at(((3, 2),), ())),
      (from: "write", to: "ask", via: at((), ((1, 1),))),
      (from: "derive", to: "ask", via: at(((3, 0),), ())),
    ),
    width: at(170pt, 154pt), height: 84pt, spacing: at((45pt, 14pt), (26pt, 26pt)),
  )
})
