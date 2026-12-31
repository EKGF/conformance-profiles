// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_dprod::OMG_ORG_SPEC_DPROD_1_0_BETA2;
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
    /// DPROD 1.0. Data products: their owner, purpose, status, and the data
    /// that goes in and out. A data product conforms if it satisfies the SHACL
    /// shapes of the specification.
    #[cfg(feature = "drafts")]
    pub const DPROD10: Self = Self::numbered(140);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token:         "dprod10",
    iri:           Iri::new("https://ekgf.org/conformance-profiles/dprod10"),
    label:         "DPROD 1.0",
    description:   "Data products: their owner, purpose, status, and the data \
                    that goes in and out. A data product conforms if it \
                    satisfies the SHACL shapes of the specification.",
    group:         Group::Dprod,
    status:        Status::BetaSpecification,
    stability:     Stability::Draft,
    options:       &[],
    specification: Some(Specification::new(
        &OMG_ORG_SPEC_DPROD_1_0_BETA2,
        Iri::new("https://www.omg.org/spec/DPROD/1.0/Beta2/"),
    )),
    compatibility: None,
    is_profile_of: &[],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[],
}];
