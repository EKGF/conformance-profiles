// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Iri, PublisherKind};

/// Who publishes a specification.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Publisher {
    /// W3C: the World Wide Web Consortium: its working groups publish the
    /// standards for RDF, OWL, SPARQL and SHACL.
    W3c,
    /// W3C N3 Community Group: a group at the W3C where anyone can take part.
    /// Its reports are not standards of the W3C.
    N3CommunityGroup,
    /// W3C SHACL Community Group: a group at the W3C where anyone can take
    /// part. Its reports are not standards of the W3C.
    ShaclCommunityGroup,
    /// RDFLib project: the people behind rdflib, owlrl and pySHACL.
    Rdflib,
    /// Oxford Semantic Technologies: the company behind RDFox.
    OxfordSemantic,
    /// Elsevier: the publisher of the Journal of Web Semantics.
    Elsevier,
}

impl Publisher {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::W3c,
            Self::N3CommunityGroup,
            Self::ShaclCommunityGroup,
            Self::Rdflib,
            Self::OxfordSemantic,
            Self::Elsevier,
        ]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::W3c => "w3c",
            Self::N3CommunityGroup => "n3-community-group",
            Self::ShaclCommunityGroup => "shacl-community-group",
            Self::Rdflib => "rdflib",
            Self::OxfordSemantic => "oxford-semantic",
            Self::Elsevier => "elsevier",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::W3c => "W3C",
            Self::N3CommunityGroup => "W3C N3 Community Group",
            Self::ShaclCommunityGroup => "W3C SHACL Community Group",
            Self::Rdflib => "RDFLib project",
            Self::OxfordSemantic => "Oxford Semantic Technologies",
            Self::Elsevier => "Elsevier",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::W3c => {
                "The World Wide Web Consortium: its working groups publish the \
                 standards for RDF, OWL, SPARQL and SHACL."
            },
            Self::N3CommunityGroup => {
                "A group at the W3C where anyone can take part. Its reports \
                 are not standards of the W3C."
            },
            Self::ShaclCommunityGroup => {
                "A group at the W3C where anyone can take part. Its reports \
                 are not standards of the W3C."
            },
            Self::Rdflib => "The people behind rdflib, owlrl and pySHACL.",
            Self::OxfordSemantic => "The company behind RDFox.",
            Self::Elsevier => "The publisher of the Journal of Web Semantics.",
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self { Self::W3c => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-w3c"),Self::N3CommunityGroup => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-n3-community-group"),Self::ShaclCommunityGroup => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-shacl-community-group"),Self::Rdflib => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-rdflib"),Self::OxfordSemantic => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-oxford-semantic"),Self::Elsevier => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-elsevier"), }
    }

    /// The website.
    #[must_use]
    pub const fn homepage(self) -> Iri {
        match self {
            Self::W3c => Iri::new("https://www.w3.org/"),
            Self::N3CommunityGroup => {
                Iri::new("https://www.w3.org/community/n3-dev/")
            },
            Self::ShaclCommunityGroup => {
                Iri::new("https://www.w3.org/community/shacl/")
            },
            Self::Rdflib => Iri::new("https://github.com/RDFLib"),
            Self::OxfordSemantic => {
                Iri::new("https://www.oxfordsemantic.tech/")
            },
            Self::Elsevier => Iri::new("https://www.elsevier.com/"),
        }
    }

    /// What sort of publisher this is.
    #[must_use]
    pub const fn kind(self) -> PublisherKind {
        match self {
            Self::W3c => PublisherKind::StandardsOrganization,
            Self::N3CommunityGroup => PublisherKind::Community,
            Self::ShaclCommunityGroup => PublisherKind::Community,
            Self::Rdflib => PublisherKind::ProductMaker,
            Self::OxfordSemantic => PublisherKind::ProductMaker,
            Self::Elsevier => PublisherKind::ScientificPublisher,
        }
    }
}

impl std::fmt::Display for Publisher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
