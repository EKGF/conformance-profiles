// With richer rules, more follows.
#import "network.typ": network
#import "style.typ": sheet

#let more-follows(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      "rdf11-simple-entailment": (at: (0, 0), name: "Simple", words: [What follows from the graph alone], to: "/rdf11-simple-entailment/"),
      "rdfs11": (at: at((1, 0), (0, 1)), name: "RDFS", words: [What follows with classes and more], to: "/rdfs11/"),
    ),
    ((from: "rdf11-simple-entailment", to: "rdfs11", label: [also follows under]),),
    width: 262pt, spacing: at((160pt, 0pt), (0pt, 40pt)),
  )
})
