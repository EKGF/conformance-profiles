use crate::{Access, Date, Iri, Publisher};

/// A text that one or more profiles name as their specification.
#[derive(Debug)]
pub(crate) struct Document {
    pub(crate) title:     &'static str,
    pub(crate) version:   Option<&'static str>,
    pub(crate) date:      Option<Date>,
    pub(crate) publisher: Publisher,
    pub(crate) access:    Access,
}

/// The text that says what a profile is: a standard, a report, an article, or
/// the source code or documentation of a product.
#[derive(Debug, Clone, Copy)]
pub struct Specification {
    document: &'static Document,
    address:  Iri,
}

impl Specification {
    pub(crate) const fn new(document: &'static Document, address: Iri) -> Self {
        Self { document, address }
    }

    /// The title.
    #[must_use]
    pub const fn title(&self) -> &'static str { self.document.title }

    /// The version as the publisher writes it, if the text has one.
    #[must_use]
    pub const fn version(&self) -> Option<&'static str> {
        self.document.version
    }

    /// The date of this version, if the text has one.
    #[must_use]
    pub const fn date(&self) -> Option<Date> { self.document.date }

    /// Who publishes it.
    #[must_use]
    pub const fn publisher(&self) -> Publisher { self.document.publisher }

    /// Whether anyone can read it without paying.
    #[must_use]
    pub const fn access(&self) -> Access { self.document.access }

    /// Where it is: this version of it, and the section if only a part of the
    /// text is about the profile.
    #[must_use]
    pub const fn address(&self) -> Iri { self.address }
}

impl PartialEq for Specification {
    /// The same address is the same specification.
    fn eq(&self, other: &Self) -> bool { self.address == other.address }
}

impl Eq for Specification {}
