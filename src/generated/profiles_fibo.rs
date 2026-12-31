// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_fibo::GITHUB_COM_EDMCOUNCIL_FIBO_RELEASES_TAG_MASTER_2026Q3;
#[cfg(feature = "drafts")]
use super::documents_fibo::OMG_ORG_SPEC_EDMC_FIBO_BE_1_1;
#[cfg(feature = "drafts")]
use super::documents_fibo::OMG_ORG_SPEC_EDMC_FIBO_FBC_1_0;
#[cfg(feature = "drafts")]
use super::documents_fibo::OMG_ORG_SPEC_EDMC_FIBO_FND_1_2;
#[cfg(feature = "drafts")]
use super::documents_fibo::OMG_ORG_SPEC_EDMC_FIBO_IND_1_0;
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
    /// FIBO, third quarter of 2026. The whole Financial Industry Business
    /// Ontology as the EDM Council published it for that quarter, with parts
    /// that OMG has not published, such as loans, securities and derivatives.
    /// The release has no conditions for conformance of its own.
    #[cfg(feature = "drafts")]
    pub const FIBO_2026Q3: Self = Self::numbered(150);
    /// FIBO Business Entities 1.1. Companies and other organizations: their
    /// legal form, who owns them and who controls them.
    #[cfg(feature = "drafts")]
    pub const FIBO_BE11: Self = Self::numbered(147);
    /// FIBO Financial Business and Commerce 1.0. Financial products and
    /// services, the companies that offer them, and the supervisors.
    #[cfg(feature = "drafts")]
    pub const FIBO_FBC10: Self = Self::numbered(148);
    /// FIBO Foundations 1.2. The general words that the other parts of FIBO
    /// build on: parties, agreements, ownership, control, money and dates. It
    /// also says what it means to conform to FIBO.
    #[cfg(feature = "drafts")]
    pub const FIBO_FND12: Self = Self::numbered(146);
    /// FIBO Indices and Indicators 1.0. Interest rates, exchange rates, market
    /// indices and figures about the economy.
    #[cfg(feature = "drafts")]
    pub const FIBO_IND10: Self = Self::numbered(149);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "fibo-fnd12",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/fibo-fnd12",
        ),
        label:         "FIBO Foundations 1.2",
        description:   "The general words that the other parts of FIBO build \
                        on: parties, agreements, ownership, control, money \
                        and dates. It also says what it means to conform to \
                        FIBO.",
        group:         Group::Fibo,
        status:        Status::FormalSpecification,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &OMG_ORG_SPEC_EDMC_FIBO_FND_1_2,
            Iri::new("https://www.omg.org/spec/EDMC-FIBO/FND/1.2/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "fibo-be11",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/fibo-be11",
        ),
        label:         "FIBO Business Entities 1.1",
        description:   "Companies and other organizations: their legal form, \
                        who owns them and who controls them.",
        group:         Group::Fibo,
        status:        Status::FormalSpecification,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &OMG_ORG_SPEC_EDMC_FIBO_BE_1_1,
            Iri::new("https://www.omg.org/spec/EDMC-FIBO/BE/1.1/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "fibo-fbc10",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/fibo-fbc10",
        ),
        label:         "FIBO Financial Business and Commerce 1.0",
        description:   "Financial products and services, the companies that \
                        offer them, and the supervisors.",
        group:         Group::Fibo,
        status:        Status::FormalSpecification,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &OMG_ORG_SPEC_EDMC_FIBO_FBC_1_0,
            Iri::new("https://www.omg.org/spec/EDMC-FIBO/FBC/1.0/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "fibo-ind10",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/fibo-ind10",
        ),
        label:         "FIBO Indices and Indicators 1.0",
        description:   "Interest rates, exchange rates, market indices and \
                        figures about the economy.",
        group:         Group::Fibo,
        status:        Status::FormalSpecification,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &OMG_ORG_SPEC_EDMC_FIBO_IND_1_0,
            Iri::new("https://www.omg.org/spec/EDMC-FIBO/IND/1.0/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "fibo-2026q3",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/fibo-2026q3",
        ),
        label:         "FIBO, third quarter of 2026",
        description:   "The whole Financial Industry Business Ontology as the \
                        EDM Council published it for that quarter, with parts \
                        that OMG has not published, such as loans, securities \
                        and derivatives. The release has no conditions for \
                        conformance of its own.",
        group:         Group::Fibo,
        status:        Status::CommunitySpecification,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_EDMCOUNCIL_FIBO_RELEASES_TAG_MASTER_2026Q3,
            Iri::new(
                "https://github.com/edmcouncil/fibo/releases/tag/master_2026Q3",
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
