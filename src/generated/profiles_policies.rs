// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_policies::REC_ODRL_MODEL_20180215;
#[cfg(feature = "drafts")]
use super::documents_policies::REC_ODRL_VOCAB_20180215;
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
    /// ODRL 2.2. Policies with the core words of ODRL and also its common
    /// words, such as kinds of actions and limits in time.
    #[cfg(feature = "drafts")]
    pub const ODRL22: Self = Self::numbered(144);
    /// ODRL 2.2 Core. What may, must not and must be done with something, with
    /// only the core words of ODRL.
    #[cfg(feature = "drafts")]
    pub const ODRL22_CORE: Self = Self::numbered(143);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "odrl22-core",
        iri:           Iri::new("http://www.w3.org/ns/odrl/2/core"),
        label:         "ODRL 2.2 Core",
        description:   "What may, must not and must be done with something, \
                        with only the core words of ODRL.",
        group:         Group::Policies,
        status:        Status::Recommendation,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &REC_ODRL_MODEL_20180215,
            Iri::new("https://www.w3.org/TR/2018/REC-odrl-model-20180215/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::ODRL22,
        ],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "odrl22",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/odrl22"),
        label:         "ODRL 2.2",
        description:   "Policies with the core words of ODRL and also its \
                        common words, such as kinds of actions and limits in \
                        time.",
        group:         Group::Policies,
        status:        Status::Recommendation,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &REC_ODRL_VOCAB_20180215,
            Iri::new("https://www.w3.org/TR/2018/REC-odrl-vocab-20180215/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
