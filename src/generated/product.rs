// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::Iri;

/// The product of a compatibility profile.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Product {
    /// owlrl: a Python package that adds the results of RDFS and OWL 2 RL rules
    /// to an rdflib graph.
    Owlrl,
    /// pySHACL: a SHACL validator in Python.
    Pyshacl,
    /// rdflib: a Python library for RDF, with a SPARQL engine.
    Rdflib,
    /// RDFox: a store for RDF with a Datalog rule engine.
    Rdfox,
}

impl Product {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[Self::Owlrl, Self::Pyshacl, Self::Rdflib, Self::Rdfox]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Owlrl => "owlrl",
            Self::Pyshacl => "pyshacl",
            Self::Rdflib => "rdflib",
            Self::Rdfox => "rdfox",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Owlrl => "owlrl",
            Self::Pyshacl => "pySHACL",
            Self::Rdflib => "rdflib",
            Self::Rdfox => "RDFox",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::Owlrl => {
                "A Python package that adds the results of RDFS and OWL 2 RL \
                 rules to an rdflib graph."
            },
            Self::Pyshacl => "A SHACL validator in Python.",
            Self::Rdflib => "A Python library for RDF, with a SPARQL engine.",
            Self::Rdfox => "A store for RDF with a Datalog rule engine.",
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self {
            Self::Owlrl => {
                Iri::new(
                    "https://ekgf.org/conformance-profiles/terms#product-owlrl",
                )
            },
            Self::Pyshacl => Iri::new(
                "https://ekgf.org/conformance-profiles/terms#product-pyshacl",
            ),
            Self::Rdflib => Iri::new(
                "https://ekgf.org/conformance-profiles/terms#product-rdflib",
            ),
            Self::Rdfox => {
                Iri::new(
                    "https://ekgf.org/conformance-profiles/terms#product-rdfox",
                )
            },
        }
    }

    /// The website.
    #[must_use]
    pub const fn homepage(self) -> Iri {
        match self {
            Self::Owlrl => Iri::new("https://github.com/RDFLib/OWL-RL"),
            Self::Pyshacl => Iri::new("https://github.com/RDFLib/pySHACL"),
            Self::Rdflib => Iri::new("https://github.com/RDFLib/rdflib"),
            Self::Rdfox => Iri::new("https://docs.oxfordsemantic.tech/"),
        }
    }
}

impl std::fmt::Display for Product {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
