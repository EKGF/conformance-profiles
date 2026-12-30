// Cards with arrows between them, each at a place of its own.
#import "style.typ": card, diagram, edge, node

// `boxes`: a name for each card, and `at`, its place as (column, row). `arrows`: `from` and `to` are names
// of cards. An arrow is straight, or bends at each place in `via`. `end` is the place where it arrives,
// for a card of more than one column (`span`). `derived` makes it a dashed line. With `label-turned`, its text goes along a line that is upright.
#let network(theme, boxes, arrows, width: 180pt, height: auto, spacing: (46pt, 26pt)) = diagram(
  spacing: spacing,
  node-inset: 0pt,
  node-outset: 0pt,
  node-corner-radius: 7pt,
  node-stroke: 0.9pt + theme.accent,
  node-fill: theme.group,
  edge-stroke: 1.5pt + theme.accent,
  edge-corner-radius: 6pt,
  ..boxes.values().map(it => node(
    it.at,
    card(theme, it.at("to", default: none), it.name, it.words,
      width: it.at("width", default: width), height: height),
    colspan: it.at("span", default: 1),
  )),
  ..arrows.map(it => edge(
    boxes.at(it.from).at,
    ..it.at("via", default: ()),
    it.at("end", default: boxes.at(it.to).at),
    "-|>",
    ..if it.at("derived", default: false) { (dash: "dashed") },
    ..if "label" in it {
      (
        text(size: 13pt, fill: theme.ink, if "link" in it { link(it.link, it.label) } else { it.label }),
      )
    },
    label-side: it.at("side", default: right),
    label-sep: 5pt,
    label-pos: it.at("pos", default: 50%),
    label-angle: if it.at("label-turned", default: false) { 90deg } else { 0deg },
  )),
)
