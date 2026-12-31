// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_RDF_SPARQL_XMLRES_20130321: Document = Document {
    title:     "SPARQL Query Results XML Format",
    version:   Some("second edition"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_RESULTS_CSV_TSV_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Results CSV and TSV Formats",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_RESULTS_JSON_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Results JSON Format",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_RESULTS_CSV_TSV_20261119: Document = Document {
    title:     "SPARQL 1.2 Query Results CSV and TSV Formats",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(19))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_RESULTS_JSON_20261217: Document = Document {
    title:     "SPARQL 1.2 Query Results JSON Format",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(17))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_RESULTS_XML_20261210: Document = Document {
    title:     "SPARQL 1.2 Query Results XML Format",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(10))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
