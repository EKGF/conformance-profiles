// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_rdf::REC_RDF11_CONCEPTS_20140225,
    crate::{
        Group,
        Iri,
        Profile,
        Stability,
        Status,
        record::Record,
        specification::Specification,
    },
};

#[cfg(feature = "drafts")]
use super::documents_rdf::CRD_RDF12_CONCEPTS_20261116;

impl Profile {
    /// RDF 1.1. Graphs and datasets without triple terms. W3C version label
    /// "1.1".
    pub const RDF11: Self = Self::numbered(0);
    /// RDF 1.2 Full. Also triple terms and text with a base direction. W3C
    /// version label "1.2".
    #[cfg(feature = "drafts")]
    pub const RDF12: Self = Self::numbered(52);
    /// RDF 1.2 Basic. RDF 1.2 without triple terms. W3C version label
    /// "1.2-basic".
    #[cfg(feature = "drafts")]
    pub const RDF12_BASIC: Self = Self::numbered(51);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token:         "rdf11",
    iri:           Iri::new("https://ekgf.org/conformance-profiles/rdf11"),
    label:         "RDF 1.1",
    description:   "Graphs and datasets without triple terms. W3C version \
                    label \"1.1\".",
    group:         Group::Rdf,
    status:        Status::Recommendation,
    stability:     Stability::Stable,
    options:       &[],
    specification: Some(Specification::new(
        &REC_RDF11_CONCEPTS_20140225,
        Iri::new("https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/"),
    )),
    compatibility: None,
    is_profile_of: &[
        #[cfg(feature = "drafts")]
        Profile::RDF12_BASIC,
    ],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[],
}];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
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
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &CRD_RDF12_CONCEPTS_20261116,
            Iri::new("https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12,
        ],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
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
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &CRD_RDF12_CONCEPTS_20261116,
            Iri::new("https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
