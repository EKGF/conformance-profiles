// The parts of SHACL 1.2. An arrow means "requires".
#import "network.typ": network
#import "style.typ": sheet

#let shacl-parts(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let turn(row) = at((), ((1, row), (1, 4)))
  network(
    theme,
    (
      "shacl12-sparql": (at: (0, 0), name: "SPARQL", words: [Checks written in SPARQL], to: "/shacl12-sparql/"),
      "shacl12-node-expr": (at: at((1, 0), (0, 1)), name: "Expressions", words: [Small calculations], to: "/shacl12-node-expr/"),
      "shacl12-inference-rules": (at: at((2, 0), (0, 2)), name: "Rules", words: [Add new facts], to: "/shacl12-inference-rules/"),
      "shacl12-profiling": (at: at((3, 0), (0, 3)), name: "Profiling", words: [Describe and package profiles], to: "/shacl12-profiling/"),
      "shacl12-core": (at: at((0, 1), (0, 4)), span: at(4, 1), width: at(640pt, 290pt), name: "Core", words: [Shapes, checks and the report], to: "/shacl12-core/"),
      "shacl12-ui": (at: at((4, 0), (0, 5)), name: "UI", words: [Forms and pages from shapes], to: "/shacl12-ui/"),
    ),
    (
      (from: "shacl12-sparql", to: "shacl12-core", via: turn(0)),
      (from: "shacl12-node-expr", to: "shacl12-core", via: turn(1), end: at((1, 1), (0, 4))),
      (from: "shacl12-inference-rules", to: "shacl12-core", via: turn(2), end: at((2, 1), (0, 4))),
      (from: "shacl12-profiling", to: "shacl12-core", via: turn(3), end: at((3, 1), (0, 4))),
    ),
    width: at(151pt, 290pt), height: at(80pt, auto), spacing: at((12pt, 34pt), (22pt, 16pt)),
  )
})
