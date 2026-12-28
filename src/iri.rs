use std::fmt;

/// An address: of a profile, a term, a specification or a website.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Iri(&'static str);

impl Iri {
    pub(crate) const fn new(text: &'static str) -> Self { Self(text) }

    /// The address as text.
    #[must_use]
    pub const fn as_str(self) -> &'static str { self.0 }
}

impl AsRef<str> for Iri {
    fn as_ref(&self) -> &str { self.0 }
}

impl fmt::Display for Iri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.pad(self.0) }
}
