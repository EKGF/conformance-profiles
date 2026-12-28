// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_RDF11_CONCEPTS_20140225: Document = Document {
    title:     "RDF 1.1 Concepts and Abstract Syntax",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static CRD_RDF12_CONCEPTS_20261116: Document = Document {
    title:     "RDF 1.2 Concepts and Abstract Data Model",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(16))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static W3C_CG_GITHUB_IO_RDF_STAR_CG_SPEC_2021_12_17_HTML: Document =
    Document {
        title:     "RDF-star and SPARQL-star",
        version:   None,
        date:      Some(Date::new(2021, Some(12), Some(17))),
        publisher: Publisher::RdfDevCommunityGroup,
        access:    Access::Free,
    };
