// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static NOTE_EARL10_SCHEMA_20170202: Document = Document {
    title:     "Evaluation and Report Language (EARL) 1.0 Schema",
    version:   None,
    date:      Some(Date::new(2017, Some(2), Some(2))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
