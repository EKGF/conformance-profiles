// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_RIF_CORE_20130205: Document = Document {
    title:     "RIF Core Dialect",
    version:   Some("second edition"),
    date:      Some(Date::new(2013, Some(2), Some(5))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_RL_20261222: Document = Document {
    title:     "SPARQL 1.2 RL",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
