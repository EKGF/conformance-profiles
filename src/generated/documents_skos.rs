// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static REC_SKOS_REFERENCE_20090818: Document = Document {
    title:     "SKOS Simple Knowledge Organization System Reference",
    version:   None,
    date:      Some(Date::new(2009, Some(8), Some(18))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
