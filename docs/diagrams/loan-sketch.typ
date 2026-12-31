// The sketch on the whiteboard in step 1 of "Start here": rough on purpose, and without links.
#import "style.typ": diagram, edge, node, sheet

#let loan-sketch(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let company(place, name, loan) = node(
    place,
    block(width: at(150pt, 128pt), {
      set align(center)
      text(style: "italic", weight: "bold", name)
      if loan != none {
        parbreak()
        text(style: "italic", fill: theme.draft, loan)
      }
    }),
  )
  let owns(from, ..places, words, pos: 50%, side: right, sep: 4pt) = edge(from, ..places, "->",
    text(size: 13pt, style: "italic", words), label-side: side, label-pos: pos, label-sep: sep)
  let holding = at((0, 1), (0, 0))
  let property = at((1, 0), (1, 1))
  let house = at((2, 0), (1, 2))
  let logistics = at((1, 1), (1, 3))
  let hotel = at((1, 2), (1, 4))
  diagram(
    spacing: at((92pt, 34pt), (6pt, 34pt)),
    node-shape: "ellipse",
    node-inset: 7pt,
    node-stroke: 1.3pt + theme.muted,
    edge-stroke: 1.3pt + theme.muted,
    company(holding, "Harbour Holding", none),
    company(property, "Harbour Property", [we lent €8 million]),
    company(house, "Quayside House Ltd", [we lent €12 million]),
    company(logistics, "Harbour Logistics", [we lent €5 million]),
    company(hotel, "Marina Hotel Ltd", [we lent €3 million]),
    ..if vertical {
      (
        owns(holding, (0, 1), property, [owns most], pos: 78%, side: left),
        owns(property, house, [owns most]),
        owns(holding, (0, 3), logistics, [owns most], pos: 90%, side: left),
        owns(holding, (0, 4), hotel, [owns a part], pos: 92%, side: left),
      )
    } else {
      (
        owns(holding, property, [owns most], side: left, sep: 11pt),
        owns(property, house, [owns most], side: right),
        owns(holding, logistics, [owns most], side: right),
        owns(holding, hotel, [owns a part], side: left, sep: 11pt),
      )
    },
  )
})
