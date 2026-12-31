// A small property graph: the connection has details of its own.
#import "network.typ": network
#import "style.typ": sheet

#let owns(theme, vertical: false, share: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let words = "/guide/words/"
  network(
    theme,
    (
      owner: (at: (0, 0), name: "Company", words: [name: Harbour Property], to: words),
      owned: (at: at((1, 0), (0, 1)), name: "Company", words: [name: Quayside House Ltd], to: words),
    ),
    ((from: "owner", to: "owned", link: words, label: [*OWNS* \ since: 2021#if share [, share: 100%]]),),
    width: 226pt, spacing: at((190pt, 0pt), (0pt, 56pt)),
  )
})
