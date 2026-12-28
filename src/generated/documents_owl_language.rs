// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_OWL2_CONFORMANCE_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Conformance",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_OWL2_SYNTAX_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Structural Specification and \
                Functional-Style Syntax",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
