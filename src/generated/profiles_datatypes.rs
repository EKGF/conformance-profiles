// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::profiles_entailment::{
        CRD_RDF12_SEMANTICS_20261217,
        REC_RDF11_MT_20140225,
    },
    crate::{
        Access,
        Date,
        Group,
        Iri,
        Profile,
        Publisher,
        Status,
        record::Record,
        specification::{Document, Specification},
    },
};

pub(super) static REC_OWL2_PROFILES_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Profiles",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

impl Profile {
    /// Datatypes of OWL 2 RL. The 32 names in the list of the OWL 2 RL profile.
    /// Not owl:real and owl:rational.
    pub const DATATYPES_OWL2_RL: Self = Self::numbered(16);
    /// Datatypes that RDF 1.1 requires. xsd:string, rdf:langString.
    pub const DATATYPES_RDF11: Self = Self::numbered(14);
    /// Datatypes that RDF 1.2 requires. xsd:string, rdf:langString,
    /// rdf:dirLangString.
    pub const DATATYPES_RDF12: Self = Self::numbered(15);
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
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "datatypes-rdf12",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/datatypes-rdf12",
        ),
        label:         "Datatypes that RDF 1.2 requires",
        description:   "xsd:string, rdf:langString, rdf:dirLangString.",
        group:         Group::Datatypes,
        status:        Status::CandidateRecommendationDraft,
        specification: Some(Specification::new(
            &CRD_RDF12_SEMANTICS_20261217,
            Iri::new(
                "https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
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
        specification: Some(Specification::new(
            &REC_OWL2_PROFILES_20121211,
            Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
];
