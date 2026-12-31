// Vocabularies that many organizations share, by what they describe.
#import "style.typ": map, sheet

#let vocabularies(theme, vertical: false) = {
  let at(token) = "/" + token + "/"
  sheet(theme, map(
    theme,
    (name: "RDF data", words: [Facts, in words \ that others know], to: "/families/rdf/"),
    (
      (title: [Words and descriptions], cards: (
        (name: "SKOS", words: [Lists of terms], state: "standard", to: at("skos")),
        (name: "Dublin Core", words: [Title, creator, date], state: "standard", to: at("dcmi-terms-2020")),
      )),
      (title: [Data to find and use], cards: (
        (name: "DCAT", words: [Catalogues of data], state: "standard", to: at("dcat3")),
        (name: "DPROD", words: [Data products], state: "draft", to: at("dprod10")),
      )),
      (title: [Origin and permission], cards: (
        (name: "PROV", words: [Where it came from], state: "standard", to: at("prov-o")),
        (name: "ODRL", words: [What you may do], state: "standard", to: at("odrl22")),
      )),
      (title: [Standards and tests], cards: (
        (name: "PROF", words: [Profiles of standards], state: "note", to: at("prof")),
        (name: "EARL", words: [Results of tests], state: "note", to: at("earl10")),
      )),
      (title: [Finance], cards: (
        (name: "FIBO at OMG", words: [Four parts], state: "standard", to: at("fibo-fnd12")),
        (name: "FIBO, quarterly", words: [Everything], state: "community", to: at("fibo-2026q3")),
      )),
    ),
    vertical: vertical,
  ))
}
