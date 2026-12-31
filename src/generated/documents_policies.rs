// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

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
