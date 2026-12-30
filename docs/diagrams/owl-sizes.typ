// The sizes of OWL 2. An arrow means "is a part of".
#import "network.typ": network
#import "style.typ": sheet

#let owl-sizes(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  network(
    theme,
    (
      "owl2-el": (at: (0, 0), name: "EL", words: [Very large vocabularies], to: "/owl2-el/"),
      "owl2-ql": (at: (0, 1), name: "QL", words: [Questions over much data], to: "/owl2-ql/"),
      "owl2-rl": (at: (0, 2), name: "RL", words: [Rules on facts], to: "/owl2-rl/"),
      "owl2-dl": (at: at((1, 1), (0, 3)), name: "DL", words: [With limits, so that a reasoner can always finish], to: "/owl2-dl/"),
      "owl2-full": (at: at((2, 1), (0, 4)), name: "Full", words: [No limits], to: "/owl2-full/"),
    ),
    (
      (from: "owl2-el", to: "owl2-dl", via: at(((1, 0),), ((1, 0), (1, 3)))),
      (from: "owl2-ql", to: "owl2-dl", via: at((), ((1, 1), (1, 3)))),
      (from: "owl2-rl", to: "owl2-dl", via: at(((1, 2),), ((1, 2), (1, 3)))),
      (from: "owl2-dl", to: "owl2-full"),
    ),
    width: at(230pt, 290pt), spacing: at((50pt, 18pt), (22pt, 22pt)),
  )
})
