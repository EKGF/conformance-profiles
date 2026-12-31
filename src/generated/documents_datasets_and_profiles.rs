// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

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
pub(super) static NOTE_DX_PROF_20191218: Document = Document {
    title:     "The Profiles Vocabulary",
    version:   None,
    date:      Some(Date::new(2019, Some(12), Some(18))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
