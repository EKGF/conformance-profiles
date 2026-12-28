// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::Iri;

/// What sort of organization or group a publisher is.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PublisherKind {
    /// standards organization: an organization whose task is to make standards.
    StandardsOrganization,
    /// community: a group of people or organizations that works in public,
    /// without the task of a standards organization.
    Community,
    /// product maker: the people or the company behind a product.
    ProductMaker,
    /// scientific publisher: a publisher of journals or books.
    ScientificPublisher,
}

impl PublisherKind {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::StandardsOrganization,
            Self::Community,
            Self::ProductMaker,
            Self::ScientificPublisher,
        ]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::StandardsOrganization => "standards-organization",
            Self::Community => "community",
            Self::ProductMaker => "product-maker",
            Self::ScientificPublisher => "scientific-publisher",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::StandardsOrganization => "standards organization",
            Self::Community => "community",
            Self::ProductMaker => "product maker",
            Self::ScientificPublisher => "scientific publisher",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::StandardsOrganization => {
                "An organization whose task is to make standards."
            },
            Self::Community => {
                "A group of people or organizations that works in public, \
                 without the task of a standards organization."
            },
            Self::ProductMaker => "The people or the company behind a product.",
            Self::ScientificPublisher => "A publisher of journals or books.",
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self { Self::StandardsOrganization => Iri::new("https://ekgf.org/conformance-profiles/terms#standards-organization"),Self::Community => Iri::new("https://ekgf.org/conformance-profiles/terms#community"),Self::ProductMaker => Iri::new("https://ekgf.org/conformance-profiles/terms#product-maker"),Self::ScientificPublisher => Iri::new("https://ekgf.org/conformance-profiles/terms#scientific-publisher"), }
    }
}

impl std::fmt::Display for PublisherKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
