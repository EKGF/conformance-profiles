// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static W3C_GITHUB_IO_SHACL_SHACL_COMPACT_SYNTAX: Document =
    Document {
        title:     "SHACL Compact Syntax",
        version:   None,
        date:      Some(Date::new(2018, Some(1), Some(9))),
        publisher: Publisher::ShaclCommunityGroup,
        access:    Access::Free,
    };

pub(super) static NOTE_SHACL_AF_20170608: Document = Document {
    title:     "SHACL Advanced Features",
    version:   None,
    date:      Some(Date::new(2017, Some(6), Some(8))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static NOTE_SHACL_JS_20170608: Document = Document {
    title:     "SHACL JavaScript Extensions",
    version:   None,
    date:      Some(Date::new(2017, Some(6), Some(8))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SHACL_20170720: Document = Document {
    title:     "Shapes Constraint Language (SHACL)",
    version:   Some("1.0"),
    date:      Some(Date::new(2017, Some(7), Some(20))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
