// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static DOI_ORG_10_1016_J_WEBSEM_2005_06_001: Document = Document {
    title:     "Completeness, decidability and complexity of entailment for \
                RDF Schema and a semantic extension involving the OWL \
                vocabulary",
    version:   None,
    date:      Some(Date::new(2005, Some(10), None)),
    publisher: Publisher::Elsevier,
    access:    Access::Paid,
};

pub(super) static REC_OWL2_DIRECT_SEMANTICS_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Direct Semantics",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_OWL2_RDF_BASED_SEMANTICS_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language RDF-Based Semantics",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
