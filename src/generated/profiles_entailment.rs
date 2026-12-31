// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_entailment::REC_RDF11_MT_20140225,
    crate::{
        Group,
        Iri,
        OptionSet,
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
    /// Datatypes that RDF 1.1 requires. xsd:string, rdf:langString.
    pub const DATATYPES_RDF11: Self = Self::numbered(8);
    /// Datatype entailment (any version). Entailment with a set D of recognized
    /// datatypes. D is a parameter, so a test has to name it. The IRI has no
    /// version; the specification named here is the current Recommendation.
    pub const D_ENTAILMENT: Self = Self::numbered(4);
    /// RDF 1.1 RDF entailment. Always recognizes xsd:string and rdf:langString.
    pub const RDF11_RDF_ENTAILMENT: Self = Self::numbered(6);
    /// RDF 1.1 simple entailment. Simple entailment of RDF 1.1.
    pub const RDF11_SIMPLE_ENTAILMENT: Self = Self::numbered(5);
    /// RDF 1.2 RDF entailment. Always recognizes xsd:string, rdf:langString and
    /// rdf:dirLangString.
    #[cfg(feature = "drafts")]
    pub const RDF12_RDF_ENTAILMENT: Self = Self::numbered(63);
    /// RDF 1.2 simple entailment. Simple entailment of RDF 1.2.
    #[cfg(feature = "drafts")]
    pub const RDF12_SIMPLE_ENTAILMENT: Self = Self::numbered(62);
    /// RDFS entailment (any version). RDF entailment plus classes, properties,
    /// domains and ranges, with the axiomatic triples. The IRI has no version;
    /// the specification named here is the current Recommendation.
    pub const RDFS: Self = Self::numbered(3);
    /// RDFS 1.1. RDFS entailment of RDF 1.1, with the infinite list of
    /// container properties.
    pub const RDFS11: Self = Self::numbered(7);
    /// RDFS 1.2. RDFS entailment of RDF 1.2, with the infinite list of
    /// container properties.
    #[cfg(feature = "drafts")]
    pub const RDFS12: Self = Self::numbered(64);
    /// RDFS-Plus. The name of an entailment regime in one W3C test for RDF 1.2
    /// (opaque-iri, not yet approved). No W3C text says which rules it has.
    /// This profile exists only to read that test.
    #[cfg(feature = "drafts")]
    pub const RDFS_PLUS: Self = Self::numbered(65);
    /// RDF entailment (any version). Simple entailment plus the RDF vocabulary
    /// and the datatypes that RDF requires. The IRI has no version; the
    /// specification named here is the current Recommendation.
    pub const RDF_ENTAILMENT: Self = Self::numbered(2);
    /// Simple entailment (any version). Blank nodes mean "something", and
    /// nothing else follows. The other regimes extend it. The IRI has no
    /// version; the specification named here is the current Recommendation.
    pub const SIMPLE_ENTAILMENT: Self = Self::numbered(1);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "simple-entailment",
        iri:           Iri::new("http://www.w3.org/ns/entailment/Simple"),
        label:         "Simple entailment (any version)",
        description:   "Blank nodes mean \"something\", and nothing else \
                        follows. The other regimes extend it. The IRI has no \
                        version; the specification named here is the current \
                        Recommendation.",
        group:         Group::Entailment,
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
        token:         "rdf-entailment",
        iri:           Iri::new("http://www.w3.org/ns/entailment/RDF"),
        label:         "RDF entailment (any version)",
        description:   "Simple entailment plus the RDF vocabulary and the \
                        datatypes that RDF requires. The IRI has no version; \
                        the specification named here is the current \
                        Recommendation.",
        group:         Group::Entailment,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::SIMPLE_ENTAILMENT],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdfs",
        iri:           Iri::new("http://www.w3.org/ns/entailment/RDFS"),
        label:         "RDFS entailment (any version)",
        description:   "RDF entailment plus classes, properties, domains and \
                        ranges, with the axiomatic triples. The IRI has no \
                        version; the specification named here is the current \
                        Recommendation.",
        group:         Group::Entailment,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::RDF_ENTAILMENT],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "d-entailment",
        iri:           Iri::new("http://www.w3.org/ns/entailment/D"),
        label:         "Datatype entailment (any version)",
        description:   "Entailment with a set D of recognized datatypes. D is \
                        a parameter, so a test has to name it. The IRI has no \
                        version; the specification named here is the current \
                        Recommendation.",
        group:         Group::Entailment,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[OptionSet::RecognizedDatatypes],
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::SIMPLE_ENTAILMENT],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf11-simple-entailment",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf11-simple-entailment",
        ),
        label:         "RDF 1.1 simple entailment",
        description:   "Simple entailment of RDF 1.1.",
        group:         Group::Entailment,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::SIMPLE_ENTAILMENT],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf11-rdf-entailment",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf11-rdf-entailment",
        ),
        label:         "RDF 1.1 RDF entailment",
        description:   "Always recognizes xsd:string and rdf:langString.",
        group:         Group::Entailment,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[
            Profile::RDF11_SIMPLE_ENTAILMENT,
            Profile::RDF_ENTAILMENT,
        ],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdfs11",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/rdfs11"),
        label:         "RDFS 1.1",
        description:   "RDFS entailment of RDF 1.1, with the infinite list of \
                        container properties.",
        group:         Group::Entailment,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RDF11_MT_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-rdf11-mt-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::RDF11_RDF_ENTAILMENT, Profile::RDFS],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "datatypes-rdf11",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/datatypes-rdf11",
        ),
        label:         "Datatypes that RDF 1.1 requires",
        description:   "xsd:string, rdf:langString.",
        group:         Group::Entailment,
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
];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "rdf12-simple-entailment",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-simple-entailment",
        ),
        label:         "RDF 1.2 simple entailment",
        description:   "Simple entailment of RDF 1.2.",
        group:         Group::Entailment,
        status:        Status::CandidateRecommendationDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &CRD_RDF12_SEMANTICS_20261217,
            Iri::new(
                "https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[Profile::SIMPLE_ENTAILMENT],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf12-rdf-entailment",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-rdf-entailment",
        ),
        label:         "RDF 1.2 RDF entailment",
        description:   "Always recognizes xsd:string, rdf:langString and \
                        rdf:dirLangString.",
        group:         Group::Entailment,
        status:        Status::CandidateRecommendationDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &CRD_RDF12_SEMANTICS_20261217,
            Iri::new(
                "https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12_SIMPLE_ENTAILMENT,
            Profile::RDF_ENTAILMENT,
        ],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdfs12",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/rdfs12"),
        label:         "RDFS 1.2",
        description:   "RDFS entailment of RDF 1.2, with the infinite list of \
                        container properties.",
        group:         Group::Entailment,
        status:        Status::CandidateRecommendationDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &CRD_RDF12_SEMANTICS_20261217,
            Iri::new(
                "https://www.w3.org/TR/2026/CRD-rdf12-semantics-20261217/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12_RDF_ENTAILMENT,
            Profile::RDFS,
        ],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdfs-plus",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdfs-plus",
        ),
        label:         "RDFS-Plus",
        description:   "The name of an entailment regime in one W3C test for \
                        RDF 1.2 (opaque-iri, not yet approved). No W3C text \
                        says which rules it has. This profile exists only to \
                        read that test.",
        group:         Group::Entailment,
        status:        Status::NoStandard,
        stability:     Stability::Draft,
        options:       &[],
        specification: None,
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
