// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_test_results::NOTE_EARL10_SCHEMA_20170202;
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
    /// EARL 1.0. Results of tests: who tested what, against what, and the
    /// outcome. The conditions for a report are in the Developer Guide.
    #[cfg(feature = "drafts")]
    pub const EARL10: Self = Self::numbered(145);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token:         "earl10",
    iri:           Iri::new("https://ekgf.org/conformance-profiles/earl10"),
    label:         "EARL 1.0",
    description:   "Results of tests: who tested what, against what, and the \
                    outcome. The conditions for a report are in the Developer \
                    Guide.",
    group:         Group::TestResults,
    status:        Status::Note,
    stability:     Stability::Draft,
    options:       &[],
    specification: Some(Specification::new(
        &NOTE_EARL10_SCHEMA_20170202,
        Iri::new("https://www.w3.org/TR/2017/NOTE-EARL10-Schema-20170202/"),
    )),
    compatibility: None,
    is_profile_of: &[],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[],
}];
