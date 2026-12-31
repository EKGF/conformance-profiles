// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_SPARQL11_ENTAILMENT_20130321: Document = Document {
    title:     "SPARQL 1.1 Entailment Regimes",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_FEDERATED_QUERY_20130321: Document = Document {
    title:     "SPARQL 1.1 Federated Query",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static REC_RDF_SPARQL_QUERY_20080115: Document = Document {
    title:     "SPARQL Query Language for RDF",
    version:   Some("1.0"),
    date:      Some(Date::new(2008, Some(1), Some(15))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_QUERY_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Language",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_UPDATE_20130321: Document = Document {
    title:     "SPARQL 1.1 Update",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_ENTAILMENT_20261217: Document = Document {
    title:     "SPARQL 1.2 Entailment Regimes",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(17))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_FEDERATED_QUERY_20260423: Document = Document {
    title:     "SPARQL 1.2 Federated Query",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(4), Some(23))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_QUERY_20261222: Document = Document {
    title:     "SPARQL 1.2 Query Language",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_UPDATE_20261222: Document = Document {
    title:     "SPARQL 1.2 Update",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
