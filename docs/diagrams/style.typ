// The look of all drawings: colours for a light and a dark page, and the cards.
#import "@preview/fletcher:0.6.0": diagram, edge, node

#let light = (
  ink: rgb("#333338"), muted: rgb("#62626d"), accent: rgb("#4051b5"),
  card: rgb("#ffffff"), line: rgb("#c9cbdc"), group: rgb("#f0f1fa"),
  base: rgb("#4051b5"), on-base: rgb("#ffffff"), on-base-muted: rgb("#dfe3ff"),
  standard: rgb("#2f855a"), draft: rgb("#c05300"), community: rgb("#8054b0"), note: rgb("#62626d"), product: rgb("#71717a"),
)
#let dark = (
  ink: rgb("#e4e4e7"), muted: rgb("#b4b4bf"), accent: rgb("#a8b2ff"),
  card: rgb("#141419"), line: rgb("#565a7c"), group: rgb("#242738"),
  base: rgb("#343b76"), on-base: rgb("#ffffff"), on-base-muted: rgb("#cfd5ff"),
  standard: rgb("#8bdfb0"), draft: rgb("#ffad66"), community: rgb("#d1b1ff"), note: rgb("#b4b4bf"), product: rgb("#b4b4bf"),
)

#let states = (
  standard: "Standard", draft: "Draft", community: "Community", product: "One company",
  note: "Note, no standard",
)

// One page as large as the drawing, without a background.
#let sheet(theme, body) = {
  set page(width: auto, height: auto, margin: 2pt, fill: none)
  set text(font: "Roboto", size: 14pt, fill: theme.ink)
  set par(leading: 6pt, spacing: 8pt)
  body
}

// The text of a card. The whole card is a link to its page. If `to` is none, the text has links of its own.
#let card(theme, to, name, words, width: 190pt, height: auto, state: none) = {
  show link: it => if to == none { text(weight: "bold", fill: theme.accent, it) } else { it }
  let whole = if to == none { body => body } else { body => link(to, body) }
  whole(block(
  width: width, height: height, inset: (x: 13pt, y: 11pt),
  {
    set align(left + horizon)
    text(size: 16pt, weight: "bold", fill: if to == none { theme.ink } else { theme.accent }, name)
    parbreak()
    text(fill: theme.ink, words)
    if state != none {
      parbreak()
      let colour = theme.at(state)
      box(baseline: -1.5pt, circle(radius: 3.5pt, fill: colour))
      h(5pt)
      text(size: 12pt, fill: colour, states.at(state))
    }
  },
  ))
}

// The text of the box that all others are built on.
#let base(theme, to, name, words, width, height) = link(to, block(
  width: width, height: height, inset: 14pt,
  {
    set align(center + horizon)
    text(size: 22pt, weight: "bold", fill: theme.on-base, name)
    parbreak()
    text(fill: theme.on-base-muted, words)
  },
))

#let gap = 10pt

// Cards beside each other, or below each other. `arrows` puts an arrow between them.
#let cards(theme, items, total, height: auto, arrows: false, vertical: false) = {
  let across = if vertical { 1 } else { items.len() }
  let between = if arrows and vertical { 26pt } else if arrows { 34pt } else { gap }
  let width = (total - between * (across - 1)) / across
  let at(i) = if vertical { (0, i) } else { (i, 0) }
  diagram(
    spacing: if vertical { (0pt, between) } else { (between, 0pt) },
    node-inset: 0pt,
    node-outset: 0pt,
    node-corner-radius: 7pt,
    node-stroke: 0.9pt + theme.line,
    node-fill: theme.card,
    edge-stroke: 1.5pt + theme.accent,
    ..items.enumerate().map(((i, it)) => node(at(i), card(theme, it.to, it.name, it.words,
      state: it.at("state", default: none), width: width, height: height))),
    ..if arrows { range(items.len() - 1).map(i => edge(at(i), at(i + 1), "-|>")) },
  )
}

// A row of the map: a question or a kind, and the cards that belong to it. `arrow` says that
// the first card is the base of the second.
#let group-body(theme, group, vertical) = {
  let row = cards(theme, group.cards, if vertical { 284pt } else { 420pt },
    height: if vertical { auto } else { 86pt }, arrows: group.at("arrow", default: false), vertical: vertical)
  let title = text(size: 15pt, weight: "bold", group.title)
  if vertical {
    block(inset: 12pt, stack(spacing: 10pt, title, row))
  } else {
    block(inset: 12pt, grid(columns: (142pt, auto), align: left + horizon, title, row))
  }
}

// A map: the base, and an arrow to each group that is built on it.
#let map(theme, start, groups, vertical: false) = {
  let row = 110pt
  let whole = groups.len() * row + (groups.len() - 1) * 14pt
  diagram(
    spacing: if vertical { (0pt, 14pt) } else { (52pt, 14pt) },
    node-inset: 0pt,
    node-outset: 0pt,
    node-corner-radius: 10pt,
    node-stroke: none,
    edge-stroke: 1.5pt + theme.accent,
    edge-corner-radius: 6pt,
    ..if vertical {
      (
        node((0, 0), base(theme, start.to, start.name, start.words, 334pt, auto),
          fill: theme.base, colspan: 2),
        // The first column is only there for the line that the arrows leave from.
        ..groups.enumerate().map(((i, it)) => node((0, i + 1), box(width: 26pt))),
        ..groups.enumerate().map(((i, it)) => node((1, i + 1), group-body(theme, it, true),
          fill: theme.group)),
        ..groups.enumerate().map(((i, _)) => edge((0, 0), (0, i + 1), (1, i + 1), "-|>")),
      )
    } else {
      (
        node((0, 0), base(theme, start.to, start.name, start.words, 176pt, whole),
          fill: theme.base, rowspan: groups.len()),
        ..groups.enumerate().map(((i, it)) => node((1, i), group-body(theme, it, false),
          fill: theme.group)),
        ..groups.enumerate().map(((i, _)) => edge((0, i), (1, i), "-|>")),
      )
    },
  )
}
