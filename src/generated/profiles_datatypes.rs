// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::{
        documents_datatypes::REC_OWL2_PROFILES_20121211,
        documents_entailment::REC_RDF11_MT_20140225,
    },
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
use super::documents_entailment::CRD_RDF12_SEMANTICS_20261217;

impl Profile {
    /// Datatypes of OWL 2 RL. The 32 names in the list of the OWL 2 RL profile.
    /// Not owl:real and owl:rational.
    pub const DATATYPES_OWL2_RL: Self = Self::numbered(9);
    /// Datatypes that RDF 1.1 requires. xsd:string, rdf:langString.
    pub const DATATYPES_RDF11: Self = Self::numbered(8);
    /// Datatypes that RDF 1.2 requires. xsd:string, rdf:langString,
    /// rdf:dirLangString.
    #[cfg(feature = "drafts")]
    pub const DATATYPES_RDF12: Self = Self::numbered(64);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "datatypes-rdf11",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/datatypes-rdf11",
        ),
        label:         "Datatypes that RDF 1.1 requires",
        description:   "xsd:string, rdf:langString.",
        group:         Group::Datatypes,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "datatypes-owl2-rl",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/datatypes-owl2-rl",
        ),
        label:         "Datatypes of OWL 2 RL",
        description:   "The 32 names in the list of the OWL 2 RL profile. Not \
                        owl:real and owl:rational.",
        group:         Group::Datatypes,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_OWL2_PROFILES_20121211,
            Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token:         "datatypes-rdf12",
    iri:           Iri::new(
        "https://ekgf.org/conformance-profiles/datatypes-rdf12",
    ),
    label:         "Datatypes that RDF 1.2 requires",
    description:   "xsd:string, rdf:langString, rdf:dirLangString.",
    group:         Group::Datatypes,
    status:        Status::CandidateRecommendationDraft,
    stability:     Stability::Draft,
    options:       &[],
    specification: Some(Specification::new(
        &CRD_RDF12_SEMANTICS_20261217,
        Iri::new("https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/"),
    )),
    compatibility: None,
    is_profile_of: &[],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[],
}];
