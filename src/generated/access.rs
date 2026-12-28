// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::Iri;

/// Whether anyone can read a specification without paying.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Access {
    /// free: Anyone can read the text without paying.
    Free,
    /// paid: the official text is for sale.
    Paid,
}

impl Access {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] { &[Self::Free, Self::Paid] }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Paid => "paid",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Paid => "paid",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::Free => "Anyone can read the text without paying.",
            Self::Paid => "The official text is for sale.",
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self {
            Self::Free => {
                Iri::new("https://ekgf.org/conformance-profiles/terms#free")
            },
            Self::Paid => {
                Iri::new("https://ekgf.org/conformance-profiles/terms#paid")
            },
        }
    }
}

impl std::fmt::Display for Access {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
