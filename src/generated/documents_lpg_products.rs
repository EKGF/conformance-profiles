// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static NEO4J_COM_DOCS_CYPHER_MANUAL_5_INTRODUCTION: Document =
    Document {
        title:     "Cypher Manual",
        version:   Some("5"),
        date:      None,
        publisher: Publisher::Neo4j,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static NEO4J_COM_DOCS_CYPHER_MANUAL_25_INTRODUCTION: Document =
    Document {
        title:     "Cypher Manual",
        version:   Some("25"),
        date:      None,
        publisher: Publisher::Neo4j,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static PGQL_LANG_ORG_SPEC_2_1: Document = Document {
    title:     "PGQL 2.1 Specification",
    version:   Some("2.1"),
    date:      Some(Date::new(2025, Some(4), Some(11))),
    publisher: Publisher::Oracle,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static TIGERGRAPH_COM_DOCS_GSQL_REF_4_3_INTRO: Document = Document {
    title:     "GSQL Language Reference",
    version:   Some("4.3"),
    date:      None,
    publisher: Publisher::Tigergraph,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static NEO4J_COM_DOCS_OPERATIONS_MANUAL_CURRENT_TUTORIAL_NEO4J_ADMIN_IMPORT: Document = Document {
    title: "Neo4j Operations Manual: Full data import",
    version: None,
    date: None,
    publisher: Publisher::Neo4j,
    access: Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static DOCS_AWS_AMAZON_COM_NEPTUNE_LATEST_USERGUIDE_BULK_LOAD_TUTORIAL_FORMAT_OPENCYPHER_HTML: Document = Document {
    title: "Amazon Neptune User Guide: Load format for openCypher data",
    version: None,
    date: None,
    publisher: Publisher::Amazon,
    access: Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static DOCS_AWS_AMAZON_COM_NEPTUNE_LATEST_USERGUIDE_BULK_LOAD_TUTORIAL_FORMAT_GREMLIN_HTML: Document = Document {
    title: "Amazon Neptune User Guide: Gremlin load data format",
    version: None,
    date: None,
    publisher: Publisher::Amazon,
    access: Access::Free,
};
