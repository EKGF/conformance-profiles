// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_N_QUADS_20140225: Document = Document {
    title:     "RDF 1.1 N-Quads",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_N_TRIPLES_20140225: Document = Document {
    title:     "RDF 1.1 N-Triples",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_RDF_SYNTAX_GRAMMAR_20140225: Document = Document {
    title:     "RDF 1.1 XML Syntax",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_TRIG_20140225: Document = Document {
    title:     "RDF 1.1 TriG",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_TURTLE_20140225: Document = Document {
    title:     "RDF 1.1 Turtle",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_JSON_LD11_20200716: Document = Document {
    title:     "JSON-LD 1.1",
    version:   Some("1.1"),
    date:      Some(Date::new(2020, Some(7), Some(16))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_JSON_LD11_API_20200716: Document = Document {
    title:     "JSON-LD 1.1 Processing Algorithms and API",
    version:   Some("1.1"),
    date:      Some(Date::new(2020, Some(7), Some(16))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static CR_RDF12_N_TRIPLES_20261222: Document = Document {
    title:     "RDF 1.2 N-Triples",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_RDF12_N_QUADS_20261218: Document = Document {
    title:     "RDF 1.2 N-Quads",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(18))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_RDF12_TRIG_20261126: Document = Document {
    title:     "RDF 1.2 TriG",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(26))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_RDF12_TURTLE_20261218: Document = Document {
    title:     "RDF 1.2 Turtle",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(18))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_RDF12_XML_20261210: Document = Document {
    title:     "RDF 1.2 XML Syntax",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(10))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
