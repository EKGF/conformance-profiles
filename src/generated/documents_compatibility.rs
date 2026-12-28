// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static DOCS_OXFORDSEMANTIC_TECH_7_7_REASONING_HTML: Document =
    Document {
        title:     "RDFox documentation: Reasoning",
        version:   Some("7.7"),
        date:      None,
        publisher: Publisher::OxfordSemantic,
        access:    Access::Free,
    };

pub(super) static GITHUB_COM_RDFLIB_OWL_RL_TREE_V7_6_2: Document = Document {
    title:     "owlrl 7.6.2, source code",
    version:   Some("7.6.2"),
    date:      Some(Date::new(2026, Some(7), Some(8))),
    publisher: Publisher::Rdflib,
    access:    Access::Free,
};

pub(super) static GITHUB_COM_RDFLIB_PYSHACL_TREE_V0_40_2: Document = Document {
    title:     "pySHACL 0.40.2, source code",
    version:   Some("0.40.2"),
    date:      Some(Date::new(2026, Some(10), Some(28))),
    publisher: Publisher::Rdflib,
    access:    Access::Free,
};

pub(super) static GITHUB_COM_RDFLIB_RDFLIB_TREE_7_6_0: Document = Document {
    title:     "rdflib 7.6.0, source code",
    version:   Some("7.6.0"),
    date:      Some(Date::new(2026, Some(2), Some(13))),
    publisher: Publisher::Rdflib,
    access:    Access::Free,
};
