// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::Iri;

/// Whether the token of a profile can still change.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Stability {
    /// stable: the token, its meaning and its address are settled. After a
    /// release they never change.
    Stable,
    /// draft: the token can still change or disappear, for example because the
    /// specification is a draft. It is not in a release.
    Draft,
}

impl Stability {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] { &[Self::Stable, Self::Draft] }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Draft => "draft",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Draft => "draft",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::Stable => {
                "The token, its meaning and its address are settled. After a \
                 release they never change."
            },
            Self::Draft => {
                "The token can still change or disappear, for example because \
                 the specification is a draft. It is not in a release."
            },
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self {
            Self::Stable => {
                Iri::new("https://ekgf.org/conformance-profiles/terms#stable")
            },
            Self::Draft => {
                Iri::new("https://ekgf.org/conformance-profiles/terms#draft")
            },
        }
    }
}

impl std::fmt::Display for Stability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
