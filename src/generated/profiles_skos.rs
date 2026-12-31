// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_skos::REC_SKOS_REFERENCE_20090818;
use crate::{
    Group,
    Iri,
    Profile,
    Stability,
    Status,
    record::Record,
    specification::Specification,
};

impl Profile {
    /// SKOS. Lists of terms, such as a thesaurus or a classification. Data must
    /// not contradict the data model of SKOS, with its integrity conditions.
    #[cfg(feature = "drafts")]
    pub const SKOS: Self = Self::numbered(135);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token:         "skos",
    iri:           Iri::new("https://ekgf.org/conformance-profiles/skos"),
    label:         "SKOS",
    description:   "Lists of terms, such as a thesaurus or a classification. \
                    Data must not contradict the data model of SKOS, with its \
                    integrity conditions.",
    group:         Group::Skos,
    status:        Status::Recommendation,
    stability:     Stability::Draft,
    options:       &[],
    specification: Some(Specification::new(
        &REC_SKOS_REFERENCE_20090818,
        Iri::new("https://www.w3.org/TR/2009/REC-skos-reference-20090818/"),
    )),
    compatibility: None,
    is_profile_of: &[],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[],
}];
