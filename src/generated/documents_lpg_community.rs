// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static S3_AMAZONAWS_COM_ARTIFACTS_OPENCYPHER_ORG_OPENCYPHER9_PDF:
    Document = Document {
    title:     "Cypher Query Language Reference, Version 9",
    version:   Some("9"),
    date:      Some(Date::new(2018, Some(3), Some(15))),
    publisher: Publisher::Opencypher,
    access:    Access::Free,
};

pub(super) static GITHUB_COM_OPENCYPHER_OPENCYPHER_RELEASES_TAG_2024_3:
    Document = Document {
    title:     "openCypher 2024.3",
    version:   Some("2024.3"),
    date:      Some(Date::new(2026, Some(3), Some(20))),
    publisher: Publisher::Opencypher,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static TINKERPOP_APACHE_ORG_DOCS_3_7_8_REFERENCE: Document =
    Document {
        title:     "TinkerPop Documentation",
        version:   Some("3.7.8"),
        date:      Some(Date::new(2026, Some(11), Some(23))),
        publisher: Publisher::Tinkerpop,
        access:    Access::Free,
    };

pub(super) static TINKERPOP_APACHE_ORG_DOCS_3_8_3_REFERENCE: Document =
    Document {
        title:     "TinkerPop Documentation",
        version:   Some("3.8.3"),
        date:      Some(Date::new(2026, Some(11), Some(23))),
        publisher: Publisher::Tinkerpop,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static TINKERPOP_APACHE_ORG_DOCS_4_0_0_BETA_4_REFERENCE: Document =
    Document {
        title:     "TinkerPop Documentation",
        version:   Some("4.0.0-beta.4"),
        date:      Some(Date::new(2026, Some(11), Some(23))),
        publisher: Publisher::Tinkerpop,
        access:    Access::Free,
    };
