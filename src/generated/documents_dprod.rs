// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static OMG_ORG_SPEC_DPROD_1_0_BETA2: Document = Document {
    title:     "Data Product Ontology (DPROD)",
    version:   Some("1.0 beta 2"),
    date:      Some(Date::new(2026, Some(9), None)),
    publisher: Publisher::Omg,
    access:    Access::Free,
};
