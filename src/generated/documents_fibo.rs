// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static OMG_ORG_SPEC_EDMC_FIBO_FND_1_2: Document = Document {
    title:     "Financial Industry Business Ontology (FIBO): Foundations",
    version:   Some("1.2"),
    date:      Some(Date::new(2017, Some(12), None)),
    publisher: Publisher::Omg,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static OMG_ORG_SPEC_EDMC_FIBO_BE_1_1: Document = Document {
    title:     "Financial Industry Business Ontology (FIBO): Business Entities",
    version:   Some("1.1"),
    date:      Some(Date::new(2018, Some(1), None)),
    publisher: Publisher::Omg,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static OMG_ORG_SPEC_EDMC_FIBO_FBC_1_0: Document = Document {
    title:     "Financial Industry Business Ontology (FIBO): Financial \
                Business and Commerce",
    version:   Some("1.0"),
    date:      Some(Date::new(2017, Some(7), None)),
    publisher: Publisher::Omg,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static OMG_ORG_SPEC_EDMC_FIBO_IND_1_0: Document = Document {
    title:     "Financial Industry Business Ontology (FIBO): Indices and \
                Indicators",
    version:   Some("1.0"),
    date:      Some(Date::new(2017, Some(7), None)),
    publisher: Publisher::Omg,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static GITHUB_COM_EDMCOUNCIL_FIBO_RELEASES_TAG_MASTER_2026Q3:
    Document = Document {
    title:     "Financial Industry Business Ontology (FIBO), Q3 2026 Release",
    version:   Some("2026 Q3"),
    date:      Some(Date::new(2026, Some(10), Some(20))),
    publisher: Publisher::EdmCouncil,
    access:    Access::Free,
};
