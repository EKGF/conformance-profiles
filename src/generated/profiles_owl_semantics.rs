// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::profiles_datatypes::REC_OWL2_PROFILES_20121211,
    crate::{
        Access,
        Date,
        Group,
        Iri,
        Profile,
        Publisher,
        Status,
        record::Record,
        specification::{Document, Specification},
    },
};

pub(super) static REC_OWL2_DIRECT_SEMANTICS_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Direct Semantics",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_OWL2_RDF_BASED_SEMANTICS_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language RDF-Based Semantics",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static DOI_ORG_10_1016_J_WEBSEM_2005_06_001: Document = Document {
    title:     "Completeness, decidability and complexity of entailment for \
                RDF Schema and a semantic extension involving the OWL \
                vocabulary",
    version:   None,
    date:      Some(Date::new(2005, Some(10), None)),
    publisher: Publisher::Elsevier,
    access:    Access::Paid,
};

impl Profile {
    /// OWL 2 Direct Semantics. Meaning of OWL 2 DL ontologies. Combine it with
    /// a language profile.
    pub const OWL2_DIRECT_SEMANTICS: Self = Self::numbered(22);
    /// OWL 2 RDF-Based Semantics. Meaning of any RDF graph with OWL terms.
    /// Includes the meaning of RDFS with datatypes.
    pub const OWL2_RDF_BASED_SEMANTICS: Self = Self::numbered(23);
    /// OWL 2 RL/RDF rules. The rules of section 4.3 (tables 4 to 9), on any RDF
    /// graph. The W3C calls them a partial axiomatization of the RDF-Based
    /// Semantics. They leave out the axiomatic triples of RDF and RDFS and some
    /// entailment rules of RDFS.
    pub const OWL2_RL_RDF_RULES: Self = Self::numbered(24);
    /// OWL 2 RL/RDF rules with RDFS. The rules together with all of RDFS. The
    /// specification allows this combination (MAY), but gives it no name.
    pub const OWL2_RL_RDF_RULES_RDFS: Self = Self::numbered(25);
    /// pD\* (ter Horst). The pD\* semantics of H. J. ter Horst: RDF Schema with
    /// a semantic extension that involves the OWL vocabulary of 2004. A journal
    /// article, not a W3C text. The OWL 2 specification names it as an
    /// inspiration for OWL 2 RL.
    pub const PD_STAR: Self = Self::numbered(26);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "owl2-direct-semantics",
    iri: Iri::new("http://www.w3.org/ns/entailment/OWL-Direct"),
    label: "OWL 2 Direct Semantics",
    description: "Meaning of OWL 2 DL ontologies. Combine it with a language profile.",
    group: Group::OwlSemantics,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_OWL2_DIRECT_SEMANTICS_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "owl2-rdf-based-semantics",
    iri: Iri::new("http://www.w3.org/ns/entailment/OWL-RDF-Based"),
    label: "OWL 2 RDF-Based Semantics",
    description: "Meaning of any RDF graph with OWL terms. Includes the meaning of RDFS with datatypes.",
    group: Group::OwlSemantics,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_OWL2_RDF_BASED_SEMANTICS_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-rdf-based-semantics-20121211/"))),
    compatibility: None,
    is_profile_of: &[Profile::OWL2_RL_RDF_RULES, Profile::RDFS],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "owl2-rl-rdf-rules",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-rl-rdf-rules"),
    label: "OWL 2 RL/RDF rules",
    description: "The rules of section 4.3 (tables 4 to 9), on any RDF graph. The W3C calls them a partial axiomatization of the RDF-Based Semantics. They leave out the axiomatic triples of RDF and RDFS and some entailment rules of RDFS.",
    group: Group::OwlSemantics,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_OWL2_PROFILES_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::DATATYPES_OWL2_RL],
    parts: &[],
    close_to: &[],
},Record {
    token: "owl2-rl-rdf-rules-rdfs",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-rl-rdf-rules-rdfs"),
    label: "OWL 2 RL/RDF rules with RDFS",
    description: "The rules together with all of RDFS. The specification allows this combination (MAY), but gives it no name.",
    group: Group::OwlSemantics,
    status: Status::NoStandard,
    specification: Some(Specification::new(&REC_OWL2_PROFILES_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules"))),
    compatibility: None,
    is_profile_of: &[Profile::OWL2_RL_RDF_RULES, Profile::RDFS],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "pd-star",
    iri: Iri::new("https://ekgf.org/conformance-profiles/pd-star"),
    label: "pD* (ter Horst)",
    description: "The pD* semantics of H. J. ter Horst: RDF Schema with a semantic extension that involves the OWL vocabulary of 2004. A journal article, not a W3C text. The OWL 2 specification names it as an inspiration for OWL 2 RL.",
    group: Group::OwlSemantics,
    status: Status::NoStandard,
    specification: Some(Specification::new(&DOI_ORG_10_1016_J_WEBSEM_2005_06_001, Iri::new("https://doi.org/10.1016/j.websem.2005.06.001"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[Profile::OWL2_RL_RDF_RULES],
}];
