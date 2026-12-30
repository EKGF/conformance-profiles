// A small property graph: the connection has details of its own.
#import "network.typ": network
#import "style.typ": sheet

#let works-for(theme, vertical: false, hours: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let words = "/guide/words/"
  network(
    theme,
    (
      ada: (at: (0, 0), name: "Person", words: [name: Ada], to: words),
      bakery: (at: at((1, 0), (0, 1)), name: "Shop", words: [name: De Korenaar], to: words),
    ),
    ((from: "ada", to: "bakery", link: words, label: [*WORKS_FOR* \ since: 2021#if hours [, hours: 32]]),),
    width: 200pt, spacing: at((190pt, 0pt), (0pt, 56pt)),
  )
})
