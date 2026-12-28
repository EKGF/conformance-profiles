// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::profiles_datatypes::REC_OWL2_PROFILES_20121211,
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

impl Profile {
    /// OWL 2 DL. Ontologies that follow the restrictions of section 3 of the
    /// structural specification.
    pub const OWL2_DL: Self = Self::numbered(18);
    /// OWL 2 EL. A part of OWL 2 DL for ontologies with very many classes and
    /// properties.
    pub const OWL2_EL: Self = Self::numbered(19);
    /// OWL 2 Full. No restrictions. The specification of the OWL 2 profiles
    /// does not call this a profile, but the W3C gave it an IRI.
    pub const OWL2_FULL: Self = Self::numbered(17);
    /// OWL 2 QL. A part of OWL 2 DL for queries over large amounts of data. A
    /// query can be rewritten to SQL.
    pub const OWL2_QL: Self = Self::numbered(20);
    /// OWL 2 RL. A part of OWL 2 DL that rules can process. It says which
    /// ontologies are allowed, not what follows from them: see
    /// owl2-rl-rdf-rules for that.
    pub const OWL2_RL: Self = Self::numbered(21);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "owl2-full",
        iri:           Iri::new("http://www.w3.org/ns/owl-profile/Full"),
        label:         "OWL 2 Full",
        description:   "No restrictions. The specification of the OWL 2 \
                        profiles does not call this a profile, but the W3C \
                        gave it an IRI.",
        group:         Group::OwlLanguage,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_OWL2_CONFORMANCE_20121211,
            Iri::new(
                "https://www.w3.org/TR/2012/REC-owl2-conformance-20121211/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "owl2-dl",
        iri:           Iri::new("http://www.w3.org/ns/owl-profile/DL"),
        label:         "OWL 2 DL",
        description:   "Ontologies that follow the restrictions of section 3 \
                        of the structural specification.",
        group:         Group::OwlLanguage,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_OWL2_SYNTAX_20121211,
            Iri::new("https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::OWL2_FULL],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "owl2-el",
        iri:           Iri::new("http://www.w3.org/ns/owl-profile/EL"),
        label:         "OWL 2 EL",
        description:   "A part of OWL 2 DL for ontologies with very many \
                        classes and properties.",
        group:         Group::OwlLanguage,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_OWL2_PROFILES_20121211,
            Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::OWL2_DL],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "owl2-ql",
        iri:           Iri::new("http://www.w3.org/ns/owl-profile/QL"),
        label:         "OWL 2 QL",
        description:   "A part of OWL 2 DL for queries over large amounts of \
                        data. A query can be rewritten to SQL.",
        group:         Group::OwlLanguage,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_OWL2_PROFILES_20121211,
            Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::OWL2_DL],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "owl2-rl",
        iri:           Iri::new("http://www.w3.org/ns/owl-profile/RL"),
        label:         "OWL 2 RL",
        description:   "A part of OWL 2 DL that rules can process. It says \
                        which ontologies are allowed, not what follows from \
                        them: see owl2-rl-rdf-rules for that.",
        group:         Group::OwlLanguage,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_OWL2_PROFILES_20121211,
            Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::OWL2_DL],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
];
