// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_n3::W3C_CG_GITHUB_IO_N3_REPORTS_20230703;
#[cfg(feature = "drafts")]
use super::documents_n3::W3C_CG_GITHUB_IO_N3_REPORTS_20230703_BUILTINS_HTML;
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
    /// Notation3. Language: RDF with formulas, variables and rules. Reasoning
    /// with it is a second type of test.
    #[cfg(feature = "drafts")]
    pub const N3: Self = Self::numbered(106);
    /// Notation3 built-in functions. The functions of Notation3, a separate
    /// document of the same group.
    #[cfg(feature = "drafts")]
    pub const N3_BUILTINS: Self = Self::numbered(107);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "n3",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/n3"),
        label:         "Notation3",
        description:   "Language: RDF with formulas, variables and rules. \
                        Reasoning with it is a second type of test.",
        group:         Group::N3,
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
        group:         Group::N3,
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
