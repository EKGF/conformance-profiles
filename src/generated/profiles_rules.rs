// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::{
        documents_rules::REC_RIF_CORE_20130205,
        documents_sparql11::REC_SPARQL11_ENTAILMENT_20130321,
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
use super::documents_rules::W3C_CG_GITHUB_IO_N3_REPORTS_20230703;
#[cfg(feature = "drafts")]
use super::documents_rules::W3C_CG_GITHUB_IO_N3_REPORTS_20230703_BUILTINS_HTML;

impl Profile {
    /// Notation3. Language: RDF with formulas, variables and rules. Reasoning
    /// with it is a second type of test.
    #[cfg(feature = "drafts")]
    pub const N3: Self = Self::numbered(89);
    /// Notation3 built-in functions. The functions of Notation3, a separate
    /// document of the same group.
    #[cfg(feature = "drafts")]
    pub const N3_BUILTINS: Self = Self::numbered(90);
    /// RIF Core. Datalog with frames, IRIs, XML Schema datatypes and the
    /// built-in functions of RIF DTB.
    pub const RIF_CORE: Self = Self::numbered(30);
    /// RIF Core entailment in SPARQL. The regime that a query uses with a RIF
    /// document. Not the language itself.
    pub const RIF_CORE_ENTAILMENT: Self = Self::numbered(31);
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
        token:         "n3",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/n3"),
        label:         "Notation3",
        description:   "Language: RDF with formulas, variables and rules. \
                        Reasoning with it is a second type of test.",
        group:         Group::Rules,
        status:        Status::CommunityGroupReport,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &W3C_CG_GITHUB_IO_N3_REPORTS_20230703,
            Iri::new("https://w3c-cg.github.io/N3/reports/20230703/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "n3-builtins",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/n3-builtins",
        ),
        label:         "Notation3 built-in functions",
        description:   "The functions of Notation3, a separate document of \
                        the same group.",
        group:         Group::Rules,
        status:        Status::CommunityGroupReport,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &W3C_CG_GITHUB_IO_N3_REPORTS_20230703_BUILTINS_HTML,
            Iri::new(
                "https://w3c-cg.github.io/N3/reports/20230703/builtins.html",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[
            #[cfg(feature = "drafts")]
            Profile::N3,
        ],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
