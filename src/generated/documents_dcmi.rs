// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static DUBLINCORE_ORG_SPECIFICATIONS_DUBLIN_CORE_DCMI_TERMS_2020_01_20: Document = Document {
    title: "DCMI Metadata Terms",
    version: None,
    date: Some(Date::new(2020, Some(1), Some(20))),
    publisher: Publisher::Dcmi,
    access: Access::Free,
};
