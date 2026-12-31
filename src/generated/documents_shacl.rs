// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static W3C_GITHUB_IO_DATA_SHAPES_SHACL12_CS: Document = Document {
    title:     "SHACL Compact Syntax",
    version:   Some("1.2"),
    date:      Some(Date::new(2025, Some(8), Some(4))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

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

#[cfg(feature = "drafts")]
pub(super) static WD_SHACL12_CORE_20261217: Document = Document {
    title:     "SHACL 1.2 Core",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(17))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SHACL12_INFERENCE_RULES_20261218: Document = Document {
    title:     "SHACL 1.2 Inference Rules",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(18))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SHACL12_NODE_EXPR_20261116: Document = Document {
    title:     "SHACL 1.2 Node Expressions",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(16))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SHACL12_PROFILING_20261215: Document = Document {
    title:     "SHACL 1.2 Profiling",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(15))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SHACL12_SPARQL_20261119: Document = Document {
    title:     "SHACL 1.2 SPARQL-Related Features",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(19))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SHACL12_UI_20261223: Document = Document {
    title:     "SHACL 1.2 User Interfaces",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(23))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
