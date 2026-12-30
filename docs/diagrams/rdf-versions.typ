// The versions of RDF. An arrow means "is a profile of".
#import "network.typ": network
#import "style.typ": sheet

#let rdf-versions(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      "rdf11": (at: (0, 0), name: "RDF 1.1", words: [Facts in three parts], to: "/rdf11/"),
      "rdf12-basic": (at: at((1, 0), (0, 1)), name: "RDF 1.2 Basic", words: [Also: direction of a text], to: "/rdf12-basic/"),
      "rdf12": (at: at((2, 0), (0, 2)), name: "RDF 1.2 Full", words: [Also: facts about facts], to: "/rdf12/"),
    ),
    (
      (from: "rdf11", to: "rdf12-basic", label: [is a profile of]),
      (from: "rdf12-basic", to: "rdf12", label: [is a profile of]),
    ),
    width: at(200pt, 230pt), spacing: at((105pt, 0pt), (0pt, 40pt)),
  )
})
