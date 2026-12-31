// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static REC_PROV_O_20130430: Document = Document {
    title:     "PROV-O: The PROV Ontology",
    version:   None,
    date:      Some(Date::new(2013, Some(4), Some(30))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static REC_PROV_CONSTRAINTS_20130430: Document = Document {
    title:     "Constraints of the PROV Data Model",
    version:   None,
    date:      Some(Date::new(2013, Some(4), Some(30))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
