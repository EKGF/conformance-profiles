// A smaller language is inside a larger one.
#import "network.typ": network
#import "style.typ": sheet

#let smaller-inside-larger(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      "owl2-el": (at: (0, 0), name: "OWL 2 EL", words: [Documents of the smaller size], to: "/owl2-el/"),
      "owl2-dl": (at: at((1, 0), (0, 1)), name: "OWL 2 DL", words: [Documents of the larger size], to: "/owl2-dl/"),
    ),
    ((from: "owl2-el", to: "owl2-dl", label: [are also documents of]),),
    width: 262pt, spacing: at((160pt, 0pt), (0pt, 40pt)),
  )
})
