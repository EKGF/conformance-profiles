// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_shacl::W3C_GITHUB_IO_DATA_SHAPES_SHACL12_CS;
#[cfg(feature = "drafts")]
use super::documents_shacl::WD_SHACL12_PROFILING_20261215;
#[cfg(feature = "drafts")]
use super::documents_shacl::WD_SHACL12_UI_20261223;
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
    /// SHACL 1.2 Compact Syntax. A short text form for a part of SHACL Core. An
    /// abandoned draft for SHACL 1.2, with the same grammar as the version for
    /// 1.0.
    #[cfg(feature = "drafts")]
    pub const SHACL12_COMPACT_SYNTAX: Self = Self::numbered(91);
    /// SHACL 1.2 Profiling. How to package shapes and how to describe profiles
    /// of SHACL, with the Profiles Vocabulary.
    #[cfg(feature = "drafts")]
    pub const SHACL12_PROFILING: Self = Self::numbered(89);
    /// SHACL 1.2 User Interfaces. Forms and views from shapes.
    #[cfg(feature = "drafts")]
    pub const SHACL12_UI: Self = Self::numbered(90);
    /// SHACL 1.2, all parts. The six parts of SHACL 1.2 together. There is no
    /// single specification document. SPARQL 1.2 RL is not one of the parts.
    #[cfg(feature = "drafts")]
    pub const SHACL12_UNION: Self = Self::numbered(92);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "shacl12-profiling",
        iri:           Iri::new("http://www.w3.org/ns/shacl/profile/profiling"),
        label:         "SHACL 1.2 Profiling",
        description:   "How to package shapes and how to describe profiles of \
                        SHACL, with the Profiles Vocabulary.",
        group:         Group::Shacl,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_SHACL12_PROFILING_20261215,
            Iri::new(
                "https://www.w3.org/TR/2026/WD-shacl12-profiling-20261215/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[
            #[cfg(feature = "drafts")]
            Profile::SHACL12_CORE,
        ],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "shacl12-ui",
        iri:           Iri::new("http://www.w3.org/ns/shacl/profile/ui"),
        label:         "SHACL 1.2 User Interfaces",
        description:   "Forms and views from shapes.",
        group:         Group::Shacl,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_SHACL12_UI_20261223,
            Iri::new("https://www.w3.org/TR/2026/WD-shacl12-ui-20261223/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "shacl12-compact-syntax",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/shacl12-compact-syntax",
        ),
        label:         "SHACL 1.2 Compact Syntax",
        description:   "A short text form for a part of SHACL Core. An \
                        abandoned draft for SHACL 1.2, with the same grammar \
                        as the version for 1.0.",
        group:         Group::Shacl,
        status:        Status::EditorsDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &W3C_GITHUB_IO_DATA_SHAPES_SHACL12_CS,
            Iri::new("https://w3c.github.io/data-shapes/shacl12-cs/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[
            #[cfg(feature = "drafts")]
            Profile::SHACL10_COMPACT_SYNTAX,
        ],
    },
    Record {
        token:         "shacl12-union",
        iri:           Iri::new("http://www.w3.org/ns/shacl/profile/union"),
        label:         "SHACL 1.2, all parts",
        description:   "The six parts of SHACL 1.2 together. There is no \
                        single specification document. SPARQL 1.2 RL is not \
                        one of the parts.",
        group:         Group::Shacl,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: None,
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[
            #[cfg(feature = "drafts")]
            Profile::SHACL12_CORE,
            #[cfg(feature = "drafts")]
            Profile::SHACL12_SPARQL,
            #[cfg(feature = "drafts")]
            Profile::SHACL12_NODE_EXPR,
            #[cfg(feature = "drafts")]
            Profile::SHACL12_INFERENCE_RULES,
            #[cfg(feature = "drafts")]
            Profile::SHACL12_PROFILING,
            #[cfg(feature = "drafts")]
            Profile::SHACL12_UI,
        ],
        replaces:      &[],
        close_to:      &[],
    },
];
