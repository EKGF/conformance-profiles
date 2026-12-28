// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static TINKERPOP_APACHE_ORG_DOCS_3_8_3_DEV_IO: Document = Document {
    title:     "TinkerPop IO Reference",
    version:   Some("3.8.3"),
    date:      Some(Date::new(2026, Some(11), Some(23))),
    publisher: Publisher::Tinkerpop,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static TINKERPOP_APACHE_ORG_DOCS_4_0_0_BETA_4_DEV_IO: Document =
    Document {
        title:     "TinkerPop IO Reference",
        version:   Some("4.0.0-beta.4"),
        date:      Some(Date::new(2026, Some(11), Some(23))),
        publisher: Publisher::Tinkerpop,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static GRAPHML_GRAPHDRAWING_ORG_SPECIFICATION_HTML: Document =
    Document {
        title:     "GraphML Specification",
        version:   Some("1.1"),
        date:      None,
        publisher: Publisher::Graphml,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static PG_FORMAT_GITHUB_IO_SPECIFICATION: Document = Document {
    title:     "Property Graph Exchange Format (PG)",
    version:   Some("1.0.0"),
    date:      Some(Date::new(2024, Some(9), Some(30))),
    publisher: Publisher::PgFormat,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static GITHUB_COM_LSZEREMETA_YARSPG_TREE_V5_0_0: Document =
    Document {
        title:     "YARS-PG 5.0.0, grammar",
        version:   Some("5.0.0"),
        date:      Some(Date::new(2024, Some(2), Some(18))),
        publisher: Publisher::YarsPg,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static GITHUB_COM_JSONGRAPH_JSON_GRAPH_SPECIFICATION: Document =
    Document {
        title:     "JSON Graph Format Specification",
        version:   Some("2"),
        date:      None,
        publisher: Publisher::JsonGraph,
        access:    Access::Free,
    };
