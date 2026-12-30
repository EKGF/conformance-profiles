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

#[cfg(feature = "drafts")]
pub(super) static DUBLINCORE_ORG_SPECIFICATIONS_DUBLIN_CORE_DCMI_TERMS_2020_01_20: Document = Document {
    title: "DCMI Metadata Terms",
    version: None,
    date: Some(Date::new(2020, Some(1), Some(20))),
    publisher: Publisher::Dcmi,
    access: Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static REC_VOCAB_DCAT_2_20200204: Document = Document {
    title:     "Data Catalog Vocabulary (DCAT) - Version 2",
    version:   None,
    date:      Some(Date::new(2020, Some(2), Some(4))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static REC_VOCAB_DCAT_3_20240822: Document = Document {
    title:     "Data Catalog Vocabulary (DCAT) - Version 3",
    version:   None,
    date:      Some(Date::new(2024, Some(8), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static OMG_ORG_SPEC_DPROD_1_0_BETA2: Document = Document {
    title:     "Data Product Ontology (DPROD)",
    version:   Some("1.0 beta 2"),
    date:      Some(Date::new(2026, Some(9), None)),
    publisher: Publisher::Omg,
    access:    Access::Free,
};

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

#[cfg(feature = "drafts")]
pub(super) static REC_ODRL_MODEL_20180215: Document = Document {
    title:     "ODRL Information Model 2.2",
    version:   None,
    date:      Some(Date::new(2018, Some(2), Some(15))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static REC_ODRL_VOCAB_20180215: Document = Document {
    title:     "ODRL Vocabulary & Expression 2.2",
    version:   None,
    date:      Some(Date::new(2018, Some(2), Some(15))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static NOTE_DX_PROF_20191218: Document = Document {
    title:     "The Profiles Vocabulary",
    version:   None,
    date:      Some(Date::new(2019, Some(12), Some(18))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static NOTE_EARL10_SCHEMA_20170202: Document = Document {
    title:     "Evaluation and Report Language (EARL) 1.0 Schema",
    version:   None,
    date:      Some(Date::new(2017, Some(2), Some(2))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
