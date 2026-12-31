// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_OWL2_PROFILES_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Profiles",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_RDF11_MT_20140225: Document = Document {
    title:     "RDF 1.1 Semantics",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static CRD_RDF12_SEMANTICS_20261217: Document = Document {
    title:     "RDF 1.2 Semantics",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(17))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
