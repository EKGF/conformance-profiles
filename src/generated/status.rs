// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::Iri;

/// How far the specification of a profile has come.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Status {
    /// International Standard: a finished standard of an international
    /// standards organization, such as ISO/IEC.
    InternationalStandard,
    /// Recommendation: a W3C Recommendation: a finished standard.
    Recommendation,
    /// Candidate Recommendation: a W3C Candidate Recommendation: complete, and
    /// waiting for implementations.
    CandidateRecommendation,
    /// Candidate Recommendation Draft: a W3C draft with changes to a Candidate
    /// Recommendation.
    CandidateRecommendationDraft,
    /// Working Draft: a W3C Working Draft. It can still change in every way.
    WorkingDraft,
    /// Note: a W3C Note. It is not a standard.
    Note,
    /// Editor's Draft: a text of the editors of a W3C Working Group. The group
    /// has not published it as its own.
    EditorsDraft,
    /// DCMI Recommendation: a finished specification of the Dublin Core
    /// Metadata Initiative.
    DcmiRecommendation,
    /// Beta specification: a specification of the OMG that is adopted but not
    /// final. Its number can still change, and so can its text.
    BetaSpecification,
    /// Formal specification: a finished specification of the OMG.
    FormalSpecification,
    /// Community Group report: a report of a W3C Community Group. It is not a
    /// standard and not on its way to become one.
    CommunityGroupReport,
    /// Community specification: a specification that a community or a company
    /// publishes outside a standards organization.
    CommunitySpecification,
    /// no standard: No standards body publishes this profile.
    NoStandard,
    /// language of a product: a company defines the language for its own
    /// product and documents it. It is not a standard.
    ProductLanguage,
    /// file format of a product: a company defines the format for its own
    /// product and documents it. It is not a standard.
    ProductFormat,
    /// behaviour of a product: What one version of a product does.
    ProductBehaviour,
}

impl Status {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::InternationalStandard,
            Self::Recommendation,
            Self::CandidateRecommendation,
            Self::CandidateRecommendationDraft,
            Self::WorkingDraft,
            Self::Note,
            Self::EditorsDraft,
            Self::DcmiRecommendation,
            Self::BetaSpecification,
            Self::FormalSpecification,
            Self::CommunityGroupReport,
            Self::CommunitySpecification,
            Self::NoStandard,
            Self::ProductLanguage,
            Self::ProductFormat,
            Self::ProductBehaviour,
        ]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::InternationalStandard => "international-standard",
            Self::Recommendation => "recommendation",
            Self::CandidateRecommendation => "candidate-recommendation",
            Self::CandidateRecommendationDraft => {
                "candidate-recommendation-draft"
            },
            Self::WorkingDraft => "working-draft",
            Self::Note => "note",
            Self::EditorsDraft => "editors-draft",
            Self::DcmiRecommendation => "dcmi-recommendation",
            Self::BetaSpecification => "beta-specification",
            Self::FormalSpecification => "formal-specification",
            Self::CommunityGroupReport => "community-group-report",
            Self::CommunitySpecification => "community-specification",
            Self::NoStandard => "no-standard",
            Self::ProductLanguage => "product-language",
            Self::ProductFormat => "product-format",
            Self::ProductBehaviour => "product-behaviour",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::InternationalStandard => "International Standard",
            Self::Recommendation => "Recommendation",
            Self::CandidateRecommendation => "Candidate Recommendation",
            Self::CandidateRecommendationDraft => {
                "Candidate Recommendation Draft"
            },
            Self::WorkingDraft => "Working Draft",
            Self::Note => "Note",
            Self::EditorsDraft => "Editor's Draft",
            Self::DcmiRecommendation => "DCMI Recommendation",
            Self::BetaSpecification => "Beta specification",
            Self::FormalSpecification => "Formal specification",
            Self::CommunityGroupReport => "Community Group report",
            Self::CommunitySpecification => "Community specification",
            Self::NoStandard => "no standard",
            Self::ProductLanguage => "language of a product",
            Self::ProductFormat => "file format of a product",
            Self::ProductBehaviour => "behaviour of a product",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::InternationalStandard => {
                "A finished standard of an international standards \
                 organization, such as ISO/IEC."
            },
            Self::Recommendation => {
                "A W3C Recommendation: a finished standard."
            },
            Self::CandidateRecommendation => {
                "A W3C Candidate Recommendation: complete, and waiting for \
                 implementations."
            },
            Self::CandidateRecommendationDraft => {
                "A W3C draft with changes to a Candidate Recommendation."
            },
            Self::WorkingDraft => {
                "A W3C Working Draft. It can still change in every way."
            },
            Self::Note => "A W3C Note. It is not a standard.",
            Self::EditorsDraft => {
                "A text of the editors of a W3C Working Group. The group has \
                 not published it as its own."
            },
            Self::DcmiRecommendation => {
                "A finished specification of the Dublin Core Metadata \
                 Initiative."
            },
            Self::BetaSpecification => {
                "A specification of the OMG that is adopted but not final. Its \
                 number can still change, and so can its text."
            },
            Self::FormalSpecification => "A finished specification of the OMG.",
            Self::CommunityGroupReport => {
                "A report of a W3C Community Group. It is not a standard and \
                 not on its way to become one."
            },
            Self::CommunitySpecification => {
                "A specification that a community or a company publishes \
                 outside a standards organization."
            },
            Self::NoStandard => "No standards body publishes this profile.",
            Self::ProductLanguage => {
                "A company defines the language for its own product and \
                 documents it. It is not a standard."
            },
            Self::ProductFormat => {
                "A company defines the format for its own product and \
                 documents it. It is not a standard."
            },
            Self::ProductBehaviour => "What one version of a product does.",
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self { Self::InternationalStandard => Iri::new("https://ekgf.org/conformance-profiles/terms#international-standard"),Self::Recommendation => Iri::new("https://ekgf.org/conformance-profiles/terms#recommendation"),Self::CandidateRecommendation => Iri::new("https://ekgf.org/conformance-profiles/terms#candidate-recommendation"),Self::CandidateRecommendationDraft => Iri::new("https://ekgf.org/conformance-profiles/terms#candidate-recommendation-draft"),Self::WorkingDraft => Iri::new("https://ekgf.org/conformance-profiles/terms#working-draft"),Self::Note => Iri::new("https://ekgf.org/conformance-profiles/terms#note"),Self::EditorsDraft => Iri::new("https://ekgf.org/conformance-profiles/terms#editors-draft"),Self::DcmiRecommendation => Iri::new("https://ekgf.org/conformance-profiles/terms#dcmi-recommendation"),Self::BetaSpecification => Iri::new("https://ekgf.org/conformance-profiles/terms#beta-specification"),Self::FormalSpecification => Iri::new("https://ekgf.org/conformance-profiles/terms#formal-specification"),Self::CommunityGroupReport => Iri::new("https://ekgf.org/conformance-profiles/terms#community-group-report"),Self::CommunitySpecification => Iri::new("https://ekgf.org/conformance-profiles/terms#community-specification"),Self::NoStandard => Iri::new("https://ekgf.org/conformance-profiles/terms#no-standard"),Self::ProductLanguage => Iri::new("https://ekgf.org/conformance-profiles/terms#product-language"),Self::ProductFormat => Iri::new("https://ekgf.org/conformance-profiles/terms#product-format"),Self::ProductBehaviour => Iri::new("https://ekgf.org/conformance-profiles/terms#product-behaviour"), }
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
