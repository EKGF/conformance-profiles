// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Iri, Publisher};

/// A set of options that a claim for a profile can name.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OptionSet {
    /// recognized datatypes: the datatypes that a reasoner recognizes. Each has
    /// an IRI as its name.
    RecognizedDatatypes,
    /// optional features of GQL: the optional features of GQL. The standard
    /// gives each a code of four characters.
    GqlFeatures,
    /// features of a graph in Gremlin: What a graph can do, such as several
    /// values for one property. The test suite marks its scenarios with them.
    GremlinFeatures,
}

impl OptionSet {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::RecognizedDatatypes,
            Self::GqlFeatures,
            Self::GremlinFeatures,
        ]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::RecognizedDatatypes => "recognized-datatypes",
            Self::GqlFeatures => "gql-features",
            Self::GremlinFeatures => "gremlin-features",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RecognizedDatatypes => "recognized datatypes",
            Self::GqlFeatures => "optional features of GQL",
            Self::GremlinFeatures => "features of a graph in Gremlin",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::RecognizedDatatypes => {
                "The datatypes that a reasoner recognizes. Each has an IRI as \
                 its name."
            },
            Self::GqlFeatures => {
                "The optional features of GQL. The standard gives each a code \
                 of four characters."
            },
            Self::GremlinFeatures => {
                "What a graph can do, such as several values for one property. \
                 The test suite marks its scenarios with them."
            },
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self { Self::RecognizedDatatypes => Iri::new("https://ekgf.org/conformance-profiles/terms#options-recognized-datatypes"),Self::GqlFeatures => Iri::new("https://ekgf.org/conformance-profiles/terms#options-gql-features"),Self::GremlinFeatures => Iri::new("https://ekgf.org/conformance-profiles/terms#options-gremlin-features"), }
    }

    /// Who gives the options their names.
    #[must_use]
    pub const fn publisher(self) -> Publisher {
        match self {
            Self::RecognizedDatatypes => Publisher::W3c,
            Self::GqlFeatures => Publisher::IsoIec,
            Self::GremlinFeatures => Publisher::Tinkerpop,
        }
    }
}

impl std::fmt::Display for OptionSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
