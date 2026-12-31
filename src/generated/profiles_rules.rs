// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::{
        documents_rules::REC_RIF_CORE_20130205,
        documents_sparql_query::REC_SPARQL11_ENTAILMENT_20130321,
    },
    crate::{
        Group,
        Iri,
        Profile,
        Stability,
        Status,
        record::Record,
        specification::Specification,
    },
};

#[cfg(feature = "drafts")]
use super::documents_rules::WD_SPARQL12_RL_20261222;

impl Profile {
    /// RIF Core. Datalog with frames, IRIs, XML Schema datatypes and the
    /// built-in functions of RIF DTB.
    pub const RIF_CORE: Self = Self::numbered(32);
    /// RIF Core entailment in SPARQL. The regime that a query uses with a RIF
    /// document. Not the language itself.
    pub const RIF_CORE_ENTAILMENT: Self = Self::numbered(33);
    /// SPARQL 1.2 RL. Rules in a syntax like SPARQL, with recursion, stratified
    /// negation, assignment, grouping and aggregates. Not related to OWL 2 RL.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_RL: Self = Self::numbered(93);
    /// SPARQL 1.2 RL, stratified. Well-formed rules that fit in layers: no rule
    /// depends on its own result through a negation, an aggregate, a
    /// calculation or a new term (section 4.4).
    #[cfg(feature = "drafts")]
    pub const SPARQL12_RL_STRATIFIED: Self = Self::numbered(95);
    /// SPARQL 1.2 RL, well-formed. Rules in which each variable has a value
    /// before it is used, and each blank node stays in one pattern (section
    /// 4.2).
    #[cfg(feature = "drafts")]
    pub const SPARQL12_RL_WELL_FORMED: Self = Self::numbered(94);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "rif-core",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rif-core",
        ),
        label:         "RIF Core",
        description:   "Datalog with frames, IRIs, XML Schema datatypes and \
                        the built-in functions of RIF DTB.",
        group:         Group::Rules,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RIF_CORE_20130205,
            Iri::new("https://www.w3.org/TR/2013/REC-rif-core-20130205/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rif-core-entailment",
        iri:           Iri::new("http://www.w3.org/ns/entailment/RIF"),
        label:         "RIF Core entailment in SPARQL",
        description:   "The regime that a query uses with a RIF document. Not \
                        the language itself.",
        group:         Group::Rules,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_SPARQL11_ENTAILMENT_20130321,
            Iri::new(
                "https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[Profile::RIF_CORE],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "sparql12-rl",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/sparql12-rl",
        ),
        label:         "SPARQL 1.2 RL",
        description:   "Rules in a syntax like SPARQL, with recursion, \
                        stratified negation, assignment, grouping and \
                        aggregates. Not related to OWL 2 RL.",
        group:         Group::Rules,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_SPARQL12_RL_20261222,
            Iri::new("https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "sparql12-rl-well-formed",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/sparql12-rl-well-formed",
        ),
        label:         "SPARQL 1.2 RL, well-formed",
        description:   "Rules in which each variable has a value before it is \
                        used, and each blank node stays in one pattern \
                        (section 4.2).",
        group:         Group::Rules,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_SPARQL12_RL_20261222,
            Iri::new("https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::SPARQL12_RL,
        ],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "sparql12-rl-stratified",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/sparql12-rl-stratified",
        ),
        label:         "SPARQL 1.2 RL, stratified",
        description:   "Well-formed rules that fit in layers: no rule depends \
                        on its own result through a negation, an aggregate, a \
                        calculation or a new term (section 4.4).",
        group:         Group::Rules,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_SPARQL12_RL_20261222,
            Iri::new("https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::SPARQL12_RL_WELL_FORMED,
        ],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
