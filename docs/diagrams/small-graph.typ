// Three things and two connections: the story that all pages use.
#import "style.typ": card, diagram, edge, node, sheet

#let small-graph(theme, vertical: false) = sheet(theme, {
  let at(step) = if vertical { (0, step) } else { (step, 0) }
  let thing(step, name, words) = node(at(step), card(theme, "/guide/words/", name, words, width: 178pt))
  let connection(step, words) = edge(at(step), at(step + 1), "-|>",
    link("/families/rdf/", text(fill: theme.ink, style: "italic", words)),
    label-side: right, label-sep: 5pt)
  diagram(
    spacing: if vertical { (0pt, 46pt) } else { (126pt, 0pt) },
    node-inset: 0pt,
    node-outset: 0pt,
    node-corner-radius: 20pt,
    node-stroke: 1.2pt + theme.accent,
    node-fill: theme.group,
    edge-stroke: 1.5pt + theme.accent,
    thing(0, "Harbour Property", [A company]),
    connection(0, [owns]),
    thing(1, "Quayside House Ltd", [A company]),
    connection(1, [borrowed from]),
    thing(2, "The bank", [The lender]),
  )
})
