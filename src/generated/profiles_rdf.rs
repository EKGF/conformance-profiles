// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{
    Access,
    Date,
    Group,
    Iri,
    Profile,
    Publisher,
    Status,
    record::Record,
    specification::{Document, Specification},
};

pub(super) static REC_RDF11_CONCEPTS_20140225: Document = Document {
    title:     "RDF 1.1 Concepts and Abstract Syntax",
    version:   Some("1.1"),
    date:      Some(Date::new(2014, Some(2), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static CRD_RDF12_CONCEPTS_20261116: Document = Document {
    title:     "RDF 1.2 Concepts and Abstract Data Model",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(16))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

impl Profile {
    /// RDF 1.1. Graphs and datasets without triple terms. W3C version label
    /// "1.1".
    pub const RDF11: Self = Self::numbered(0);
    /// RDF 1.2 Full. Also triple terms and text with a base direction. W3C
    /// version label "1.2".
    pub const RDF12: Self = Self::numbered(2);
    /// RDF 1.2 Basic. RDF 1.2 without triple terms. W3C version label
    /// "1.2-basic".
    pub const RDF12_BASIC: Self = Self::numbered(1);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "rdf11",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/rdf11"),
        label:         "RDF 1.1",
        description:   "Graphs and datasets without triple terms. W3C version \
                        label \"1.1\".",
        group:         Group::Rdf,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_RDF11_CONCEPTS_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::RDF12_BASIC],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf12-basic",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-basic",
        ),
        label:         "RDF 1.2 Basic",
        description:   "RDF 1.2 without triple terms. W3C version label \
                        \"1.2-basic\".",
        group:         Group::Rdf,
        status:        Status::CandidateRecommendationDraft,
        specification: Some(Specification::new(
            &CRD_RDF12_CONCEPTS_20261116,
            Iri::new("https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::RDF12],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf12",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/rdf12"),
        label:         "RDF 1.2 Full",
        description:   "Also triple terms and text with a base direction. W3C \
                        version label \"1.2\".",
        group:         Group::Rdf,
        status:        Status::CandidateRecommendationDraft,
        specification: Some(Specification::new(
            &CRD_RDF12_CONCEPTS_20261116,
            Iri::new("https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
];
