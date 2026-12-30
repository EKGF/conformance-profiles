// Four formats for RDF. An arrow means "is extended by".
#import "network.typ": network
#import "style.typ": sheet

#let rdf-formats(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      n-triples: (at: (0, 0), name: "N-Triples", words: [One fact on each line], to: "/rdf11-n-triples/"),
      turtle: (at: at((1, 0), (0, 1)), name: "Turtle", words: [Short, for people], to: "/rdf11-turtle/"),
      trig: (at: at((2, 0), (0, 2)), name: "TriG", words: [Turtle with several graphs], to: "/rdf11-trig/"),
      n-quads: (at: at((1, 1), (1, 1)), name: "N-Quads", words: [N-Triples with several graphs], to: "/rdf11-n-quads/"),
    ),
    (
      (from: "n-triples", to: "turtle"),
      (from: "turtle", to: "trig"),
      (from: "n-triples", to: "n-quads", via: at(((0, 1),), ((1, 0),))),
    ),
    width: at(230pt, 156pt), height: at(64pt, 84pt), spacing: at((50pt, 18pt), (22pt, 28pt)),
  )
})
