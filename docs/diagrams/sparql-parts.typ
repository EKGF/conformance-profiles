// How the parts of SPARQL work together.
#import "network.typ": network
#import "style.typ": sheet

#let sparql-parts(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      program: (at: (0, 0), name: "Your program", words: [Asks, or changes], to: "/guide/words/"),
      service: (at: at((1, 0), (0, 1)), name: "A service", words: [Gives access to the data], to: "/sparql11-protocol/"),
      query: (at: at((2, 0), (0, 2)), name: "Query", words: [Ask], to: "/sparql11-query/"),
      update: (at: at((2, 1), (1, 2)), name: "Update", words: [Change], to: "/sparql11-update/"),
      other: (at: at((3, 0), (0, 3)), name: "Other service", words: [Has more data], to: "/sparql11-federated-query/"),
    ),
    (
      (from: "program", to: "service", label: [protocol], link: "/sparql11-protocol/"),
      (from: "service", to: "query"),
      (from: "service", to: "update", via: at(((1, 1),), ((1, 1),))),
      (from: "query", to: "other", label: [federated], link: "/sparql11-federated-query/"),
      (from: "query", to: "program", via: at(((2, -1), (0, -1)), ((-1, 2), (-1, 0))), side: at(left, right), pos: at(50%, 50%),
        label: [results in JSON, XML, CSV or TSV], label-turned: vertical, link: "/families/sparql/#a-family-of-eleven"),
    ),
    width: at(140pt, 140pt), height: 80pt, spacing: at((84pt, 22pt), (24pt, 34pt)),
  )
})
