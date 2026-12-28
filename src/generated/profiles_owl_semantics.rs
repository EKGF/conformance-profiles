// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::{
        documents_datatypes::REC_OWL2_PROFILES_20121211,
        documents_owl_semantics::{
            REC_OWL2_DIRECT_SEMANTICS_20121211,
            REC_OWL2_RDF_BASED_SEMANTICS_20121211,
        },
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
use super::documents_owl_semantics::DOI_ORG_10_1016_J_WEBSEM_2005_06_001;

impl Profile {
    /// OWL 2 Direct Semantics. Meaning of OWL 2 DL ontologies. Combine it with
    /// a language profile.
    pub const OWL2_DIRECT_SEMANTICS: Self = Self::numbered(14);
    /// OWL 2 RDF-Based Semantics. Meaning of any RDF graph with OWL terms.
    /// Includes the meaning of RDFS with datatypes.
    pub const OWL2_RDF_BASED_SEMANTICS: Self = Self::numbered(15);
    /// OWL 2 RL/RDF rules. The rules of section 4.3 (tables 4 to 9), on any RDF
    /// graph. The W3C calls them a partial axiomatization of the RDF-Based
    /// Semantics. They leave out the axiomatic triples of RDF and RDFS and some
    /// entailment rules of RDFS.
    #[cfg(feature = "drafts")]
    pub const OWL2_RL_RDF_RULES: Self = Self::numbered(59);
    /// OWL 2 RL/RDF rules with RDFS. The rules together with all of RDFS. The
    /// specification allows this combination (MAY), but gives it no name.
    #[cfg(feature = "drafts")]
    pub const OWL2_RL_RDF_RULES_RDFS: Self = Self::numbered(60);
    /// pD\* (ter Horst). The pD\* semantics of H. J. ter Horst: RDF Schema with
    /// a semantic extension that involves the OWL vocabulary of 2004. A journal
    /// article, not a W3C text. The OWL 2 specification names it as an
    /// inspiration for OWL 2 RL.
    #[cfg(feature = "drafts")]
    pub const PD_STAR: Self = Self::numbered(61);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "owl2-direct-semantics",
    iri: Iri::new("http://www.w3.org/ns/entailment/OWL-Direct"),
    label: "OWL 2 Direct Semantics",
    description: "Meaning of OWL 2 DL ontologies. Combine it with a language profile.",
    group: Group::OwlSemantics,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_OWL2_DIRECT_SEMANTICS_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "owl2-rdf-based-semantics",
    iri: Iri::new("http://www.w3.org/ns/entailment/OWL-RDF-Based"),
    label: "OWL 2 RDF-Based Semantics",
    description: "Meaning of any RDF graph with OWL terms. Includes the meaning of RDFS with datatypes.",
    group: Group::OwlSemantics,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_OWL2_RDF_BASED_SEMANTICS_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-rdf-based-semantics-20121211/"))),
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::OWL2_RL_RDF_RULES, Profile::RDFS],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "owl2-rl-rdf-rules",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-rl-rdf-rules"),
    label: "OWL 2 RL/RDF rules",
    description: "The rules of section 4.3 (tables 4 to 9), on any RDF graph. The W3C calls them a partial axiomatization of the RDF-Based Semantics. They leave out the axiomatic triples of RDF and RDFS and some entailment rules of RDFS.",
    group: Group::OwlSemantics,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_OWL2_PROFILES_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::DATATYPES_OWL2_RL],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "owl2-rl-rdf-rules-rdfs",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-rl-rdf-rules-rdfs"),
    label: "OWL 2 RL/RDF rules with RDFS",
    description: "The rules together with all of RDFS. The specification allows this combination (MAY), but gives it no name.",
    group: Group::OwlSemantics,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_OWL2_PROFILES_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules"))),
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::OWL2_RL_RDF_RULES, Profile::RDFS],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "pd-star",
    iri: Iri::new("https://ekgf.org/conformance-profiles/pd-star"),
    label: "pD* (ter Horst)",
    description: "The pD* semantics of H. J. ter Horst: RDF Schema with a semantic extension that involves the OWL vocabulary of 2004. A journal article, not a W3C text. The OWL 2 specification names it as an inspiration for OWL 2 RL.",
    group: Group::OwlSemantics,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&DOI_ORG_10_1016_J_WEBSEM_2005_06_001, Iri::new("https://doi.org/10.1016/j.websem.2005.06.001"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[#[cfg(feature = "drafts")] Profile::OWL2_RL_RDF_RULES],
}];
