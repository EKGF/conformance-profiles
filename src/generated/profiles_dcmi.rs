// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_dcmi::DUBLINCORE_ORG_SPECIFICATIONS_DUBLIN_CORE_DCMI_TERMS_2020_01_20;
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
    /// DCMI Metadata Terms. Title, creator, date, licence and other words to
    /// describe anything: the Dublin Core. The specification has no conditions
    /// for conformance.
    #[cfg(feature = "drafts")]
    pub const DCMI_TERMS_2020: Self = Self::numbered(136);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "dcmi-terms-2020",
    iri: Iri::new("https://ekgf.org/conformance-profiles/dcmi-terms-2020"),
    label: "DCMI Metadata Terms",
    description: "Title, creator, date, licence and other words to describe anything: the Dublin Core. The specification has no conditions for conformance.",
    group: Group::Dcmi,
    status: Status::DcmiRecommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&DUBLINCORE_ORG_SPECIFICATIONS_DUBLIN_CORE_DCMI_TERMS_2020_01_20, Iri::new("https://www.dublincore.org/specifications/dublin-core/dcmi-terms/2020-01-20/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
