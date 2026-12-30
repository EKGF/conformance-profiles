// The levels of Datalog, and the extras that a product can add to each of them.
#import "style.typ": cards, sheet

#let datalog-levels(theme, vertical: false) = sheet(theme, {
  let total = if vertical { 334pt } else { 814pt }
  let inside = total - 24pt
  let row(items, height, arrows: false) = cards(theme, items, inside,
    height: if vertical { auto } else { height }, arrows: arrows, vertical: vertical)
  let group(title, body) = block(width: total, inset: 12pt, radius: 10pt, fill: theme.group,
    stack(spacing: 10pt, text(size: 15pt, weight: "bold", title), body))
  stack(
    spacing: 14pt,
    group([Levels: each adds to the one before], row((
      (name: "Simple rules", words: [A rule can't use its own result], to: "/datalog-nonrecursive/"),
      (name: "+ recursion", words: [Chains of any length], to: "/datalog-positive/"),
      (name: "+ not", words: [What is not in the facts], to: "/datalog-stratified/"),
      (name: "+ count, sum", words: [Totals of a finished list], to: "/datalog-stratified-aggregates/"),
    ), 82pt, arrows: true)),
    group([Extras: a product can add them to any level], row((
      (name: "Calculations", words: [`Y = X + 1`], to: "/datalog-built-ins/"),
      (name: "Named graphs", words: [Parts of a dataset], to: "/datalog-named-graphs/"),
      (name: "More places", words: [Not only triples], to: "/datalog-n-ary/"),
      (name: "New things", words: [Made from known ones], to: "/datalog-skolem-terms/"),
      (name: "Equality", words: [Two names, one thing], to: "/datalog-equality/"),
    ), 82pt)),
  )
})
