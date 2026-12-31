// The fact that the rules of step 3 find. A dashed arrow is a fact that nobody entered.
#import "network.typ": network
#import "style.typ": sheet

#let loan-control(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let thing(wide, narrow, name, words) = (at: at(wide, narrow), name: name, words: words, to: "/families/rules/")
  network(
    theme,
    (
      holding: thing((0, 1), (0, 0), "Harbour Holding", [The group]),
      property: thing((1, 1), (0, 1), "Harbour Property", [Controlled]),
      house: thing((2, 1), (0, 2), "Quayside House Ltd", [Controlled]),
      logistics: thing((1, 2), (0, 3), "Harbour Logistics", [Controlled]),
      hotel: thing((1, 3), (0, 4), "Marina Hotel Ltd", [Owned only in part]),
    ),
    (
      (from: "holding", to: "property", label: [owns most of], side: at(left, right)),
      (from: "property", to: "house", label: [owns most of], side: at(left, right)),
      (from: "holding", to: "logistics", via: at(((0, 2),), ((-1, 0), (-1, 3))), label: at([owns most of], none), pos: 70%, side: left),
      (from: "holding", to: "hotel", via: at(((0, 3),), ((-1, 0), (-1, 4))), label: at([owns a part of], none), pos: 80%, side: left),
      (from: "holding", to: "house", via: at(((0, 0), (2, 0)), ((1, 0), (1, 2))), derived: true, label: [controls], label-turned: vertical, side: at(left, right)),
    ),
    width: at(186pt, 200pt), height: 62pt, spacing: at((104pt, 26pt), (34pt, 34pt)),
  )
})
