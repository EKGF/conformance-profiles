// The facts that the rules of step 3 find. A dashed arrow is a fact that nobody wrote.
#import "network.typ": network
#import "style.typ": sheet

#let derived(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let thing(wide, narrow, name, words) = (at: at(wide, narrow), name: name, words: words, to: "/families/rules/")
  network(
    theme,
    (
      bakery: thing((2, 0), (0, 2), "The bakery", [A bakery]),
      wholesaler: thing((1, 1), (1, 1), "The wholesaler", [A company]),
      mill: thing((0, 1), (1, 0), "The mill", [A company]),
      kiosk: thing((2, 2), (2, 2), "The kiosk", [A shop]),
    ),
    (
      (from: "mill", to: "wholesaler", label: [supplies]),
      (from: "wholesaler", to: "bakery", via: at(((2, 1),), ((1, 2),)), label: at([supplies], none), pos: 30%),
      (from: "wholesaler", to: "kiosk", via: at(((2, 1),), ((1, 2),))),
      (from: "bakery", to: "mill", via: at(((0, 0),), ((0, 0),)), derived: true, label: [depends on], label-turned: vertical, side: right),
      (from: "kiosk", to: "mill", via: at(((0, 2),), ((2, 0),)), derived: true, label: [depends on], label-turned: vertical, side: left),
    ),
    width: at(150pt, 102pt), height: 66pt, spacing: at((100pt, 30pt), (12pt, 46pt)),
  )
})
