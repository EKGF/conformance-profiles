// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_provenance::REC_PROV_CONSTRAINTS_20130430;
#[cfg(feature = "drafts")]
use super::documents_provenance::REC_PROV_O_20130430;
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
    /// PROV-CONSTRAINTS. Which descriptions of an origin are valid. For
    /// example, nothing is used before it exists.
    #[cfg(feature = "drafts")]
    pub const PROV_CONSTRAINTS: Self = Self::numbered(142);
    /// PROV-O. Where something came from: who made it, when, with what, and
    /// from what.
    #[cfg(feature = "drafts")]
    pub const PROV_O: Self = Self::numbered(141);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "prov-o",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/prov-o"),
        label:         "PROV-O",
        description:   "Where something came from: who made it, when, with \
                        what, and from what.",
        group:         Group::Provenance,
        status:        Status::Recommendation,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &REC_PROV_O_20130430,
            Iri::new("https://www.w3.org/TR/2013/REC-prov-o-20130430/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "prov-constraints",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/prov-constraints",
        ),
        label:         "PROV-CONSTRAINTS",
        description:   "Which descriptions of an origin are valid. For \
                        example, nothing is used before it exists.",
        group:         Group::Provenance,
        status:        Status::Recommendation,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &REC_PROV_CONSTRAINTS_20130430,
            Iri::new(
                "https://www.w3.org/TR/2013/REC-prov-constraints-20130430/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
