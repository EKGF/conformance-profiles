// The six steps of "Start here", as a path.
#import "network.typ": network
#import "style.typ": sheet

#let start-route(theme, vertical: false) = sheet(theme, {
  let at(wide, narrow) = if vertical { narrow } else { wide }
  let step(wide, narrow, name, words, page) = (at: at(wide, narrow), name: name, words: words, to: "/start/" + page + "/")
  network(
    theme,
    (
      facts: step((0, 0), (0, 0), "1. Write facts", [RDF], "facts"),
      meaning: step((1, 0), (0, 1), "2. Say what words mean", [RDFS and OWL], "meaning"),
      rules: step((2, 0), (0, 2), "3. Derive new facts", [Rules, SPARQL RL], "rules"),
      validation: step((2, 1), (0, 3), "4. Validate", [SHACL], "validation"),
      questions: step((1, 1), (0, 4), "5. Ask questions", [SPARQL], "questions"),
      share: step((0, 1), (0, 5), "6. Share, and choose", [DCAT, PROV and others], "share"),
    ),
    (
      (from: "facts", to: "meaning"),
      (from: "meaning", to: "rules"),
      (from: "rules", to: "validation"),
      (from: "validation", to: "questions"),
      (from: "questions", to: "share"),
    ),
    width: at(214pt, 260pt), height: 66pt, spacing: at((46pt, 34pt), (0pt, 24pt)),
  )
})
