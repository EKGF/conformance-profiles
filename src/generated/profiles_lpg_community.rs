// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_lpg_community::{
        GITHUB_COM_OPENCYPHER_OPENCYPHER_RELEASES_TAG_2024_3,
        S3_AMAZONAWS_COM_ARTIFACTS_OPENCYPHER_ORG_OPENCYPHER9_PDF,
        TINKERPOP_APACHE_ORG_DOCS_3_8_3_REFERENCE,
    },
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
use super::documents_lpg_community::TINKERPOP_APACHE_ORG_DOCS_3_7_8_REFERENCE;
#[cfg(feature = "drafts")]
use super::documents_lpg_community::TINKERPOP_APACHE_ORG_DOCS_4_0_0_BETA_4_REFERENCE;

impl Profile {
    /// Gremlin 3.7. The traversal language of Apache TinkerPop, maintained
    /// line.
    #[cfg(feature = "drafts")]
    pub const GREMLIN_3_7: Self = Self::numbered(101);
    /// Gremlin 3.8. The traversal language of Apache TinkerPop, current stable
    /// line.
    pub const GREMLIN_3_8: Self = Self::numbered(50);
    /// Gremlin 4.0 (beta). The next line of Apache TinkerPop. It can still
    /// change.
    #[cfg(feature = "drafts")]
    pub const GREMLIN_4_0: Self = Self::numbered(102);
    /// openCypher 2024.3. openCypher 9 with a first part of the grammar of GQL.
    /// The number is the year of the GQL edition and a running number.
    pub const OPENCYPHER_2024_3: Self = Self::numbered(49);
    /// openCypher 9. The last version before the project turned towards GQL.
    pub const OPENCYPHER_9: Self = Self::numbered(48);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "opencypher-9",
    iri: Iri::new("https://ekgf.org/conformance-profiles/opencypher-9"),
    label: "openCypher 9",
    description: "The last version before the project turned towards GQL.",
    group: Group::LpgCommunity,
    status: Status::CommunitySpecification,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&S3_AMAZONAWS_COM_ARTIFACTS_OPENCYPHER_ORG_OPENCYPHER9_PDF, Iri::new("https://s3.amazonaws.com/artifacts.opencypher.org/openCypher9.pdf"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "opencypher-2024.3",
    iri: Iri::new("https://ekgf.org/conformance-profiles/opencypher-2024.3"),
    label: "openCypher 2024.3",
    description: "openCypher 9 with a first part of the grammar of GQL. The number is the year of the GQL edition and a running number.",
    group: Group::LpgCommunity,
    status: Status::CommunitySpecification,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&GITHUB_COM_OPENCYPHER_OPENCYPHER_RELEASES_TAG_2024_3, Iri::new("https://github.com/opencypher/openCypher/releases/tag/2024.3"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[Profile::OPENCYPHER_9],
    close_to: &[Profile::GQL_2024],
},Record {
    token: "gremlin-3.8",
    iri: Iri::new("https://ekgf.org/conformance-profiles/gremlin-3.8"),
    label: "Gremlin 3.8",
    description: "The traversal language of Apache TinkerPop, current stable line.",
    group: Group::LpgCommunity,
    status: Status::CommunitySpecification,
    stability: Stability::Stable,
    options: &[OptionSet::GremlinFeatures],
    specification: Some(Specification::new(&TINKERPOP_APACHE_ORG_DOCS_3_8_3_REFERENCE, Iri::new("https://tinkerpop.apache.org/docs/3.8.3/reference/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[#[cfg(feature = "drafts")] Profile::GREMLIN_3_7],
}];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "gremlin-3.7",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/gremlin-3.7",
        ),
        label:         "Gremlin 3.7",
        description:   "The traversal language of Apache TinkerPop, \
                        maintained line.",
        group:         Group::LpgCommunity,
        status:        Status::CommunitySpecification,
        stability:     Stability::Draft,
        options:       &[OptionSet::GremlinFeatures],
        specification: Some(Specification::new(
            &TINKERPOP_APACHE_ORG_DOCS_3_7_8_REFERENCE,
            Iri::new("https://tinkerpop.apache.org/docs/3.7.8/reference/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "gremlin-4.0",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/gremlin-4.0",
        ),
        label:         "Gremlin 4.0 (beta)",
        description:   "The next line of Apache TinkerPop. It can still \
                        change.",
        group:         Group::LpgCommunity,
        status:        Status::CommunitySpecification,
        stability:     Stability::Draft,
        options:       &[OptionSet::GremlinFeatures],
        specification: Some(Specification::new(
            &TINKERPOP_APACHE_ORG_DOCS_4_0_0_BETA_4_REFERENCE,
            Iri::new(
                "https://tinkerpop.apache.org/docs/4.0.0-beta.4/reference/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[Profile::GREMLIN_3_8],
    },
];
