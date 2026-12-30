// The facts of three organizations, joined. All in one graph.
#import "network.typ": network
#import "style.typ": sheet

#let joined(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let thing(wide, narrow, name, words) = (at: at(wide, narrow), name: name, words: words, to: "/families/rdf/")
  network(
    theme,
    (
      mill: thing((0, 0), (0, 0), "The mill", [A company]),
      wholesaler: thing((1, 0), (0, 1), "The wholesaler", [A company]),
      bakery: thing((2, 0), (0, 2), "The bakery", [A bakery]),
      kiosk: thing((2, 1), (1, 1), "The kiosk", [A shop]),
      ada: thing((3, 0), (0, 3), "Ada", [A person]),
    ),
    (
      (from: "mill", to: "wholesaler", label: [supplies]),
      (from: "wholesaler", to: "bakery", label: [supplies]),
      (from: "wholesaler", to: "kiosk", via: at(((1, 1),), ()), label: [supplies], pos: at(72%, 50%)),
      (from: "ada", to: "bakery", label: [works for], side: at(left, right)),
    ),
    width: at(138pt, 142pt), height: 62pt, spacing: at((78pt, 34pt), (68pt, 40pt)),
  )
})
