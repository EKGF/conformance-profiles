// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_shacl12::WD_SHACL12_CORE_20261217;
#[cfg(feature = "drafts")]
use super::documents_shacl12::WD_SHACL12_INFERENCE_RULES_20261218;
#[cfg(feature = "drafts")]
use super::documents_shacl12::WD_SHACL12_NODE_EXPR_20261116;
#[cfg(feature = "drafts")]
use super::documents_shacl12::WD_SHACL12_PROFILING_20261215;
#[cfg(feature = "drafts")]
use super::documents_shacl12::WD_SHACL12_SPARQL_20261119;
#[cfg(feature = "drafts")]
use super::documents_shacl12::WD_SHACL12_UI_20261223;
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
    /// SHACL 1.2 Core. Shapes, constraints, paths, simple node expressions,
    /// report.
    #[cfg(feature = "drafts")]
    pub const SHACL12_CORE: Self = Self::numbered(82);
    /// SHACL 1.2 Inference Rules. Triple rules, SPARQL rules, conditions,
    /// layers and order, and rule templates.
    #[cfg(feature = "drafts")]
    pub const SHACL12_INFERENCE_RULES: Self = Self::numbered(85);
    /// SHACL 1.2 Node Expressions. Functions that compute nodes, and
    /// constraints that use them. Dynamic SHACL is optional.
    #[cfg(feature = "drafts")]
    pub const SHACL12_NODE_EXPR: Self = Self::numbered(84);
    /// SHACL 1.2 Profiling. How to package shapes and how to describe profiles
    /// of SHACL, with the Profiles Vocabulary.
    #[cfg(feature = "drafts")]
    pub const SHACL12_PROFILING: Self = Self::numbered(86);
    /// SHACL 1.2 SPARQL-Related Features. Three parts that a processor can have
    /// separately. The W3C test suite calls them SPARQLValidation,
    /// SPARQLNodeExpr and SPARQLCustomFunctions.
    #[cfg(feature = "drafts")]
    pub const SHACL12_SPARQL: Self = Self::numbered(83);
    /// SHACL 1.2 User Interfaces. Forms and views from shapes.
    #[cfg(feature = "drafts")]
    pub const SHACL12_UI: Self = Self::numbered(87);
    /// SHACL 1.2, all parts. The six parts of SHACL 1.2 together. There is no
    /// single specification document. SPARQL 1.2 RL is not one of the parts.
    #[cfg(feature = "drafts")]
    pub const SHACL12_UNION: Self = Self::numbered(88);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "shacl12-core",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/core"),
    label: "SHACL 1.2 Core",
    description: "Shapes, constraints, paths, simple node expressions, report.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SHACL12_CORE_20261217, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-core-20261217/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-sparql",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/sparql"),
    label: "SHACL 1.2 SPARQL-Related Features",
    description: "Three parts that a processor can have separately. The W3C test suite calls them SPARQLValidation, SPARQLNodeExpr and SPARQLCustomFunctions.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SHACL12_SPARQL_20261119, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-sparql-20261119/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SHACL12_CORE],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-node-expr",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/node-expr"),
    label: "SHACL 1.2 Node Expressions",
    description: "Functions that compute nodes, and constraints that use them. Dynamic SHACL is optional.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SHACL12_NODE_EXPR_20261116, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SHACL12_CORE],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-inference-rules",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/rules"),
    label: "SHACL 1.2 Inference Rules",
    description: "Triple rules, SPARQL rules, conditions, layers and order, and rule templates.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SHACL12_INFERENCE_RULES_20261218, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261218/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SHACL12_CORE],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-profiling",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/profiling"),
    label: "SHACL 1.2 Profiling",
    description: "How to package shapes and how to describe profiles of SHACL, with the Profiles Vocabulary.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SHACL12_PROFILING_20261215, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-profiling-20261215/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SHACL12_CORE],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-ui",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/ui"),
    label: "SHACL 1.2 User Interfaces",
    description: "Forms and views from shapes.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SHACL12_UI_20261223, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-ui-20261223/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-union",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/union"),
    label: "SHACL 1.2, all parts",
    description: "The six parts of SHACL 1.2 together. There is no single specification document. SPARQL 1.2 RL is not one of the parts.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[#[cfg(feature = "drafts")] Profile::SHACL12_CORE, #[cfg(feature = "drafts")] Profile::SHACL12_SPARQL, #[cfg(feature = "drafts")] Profile::SHACL12_NODE_EXPR, #[cfg(feature = "drafts")] Profile::SHACL12_INFERENCE_RULES, #[cfg(feature = "drafts")] Profile::SHACL12_PROFILING, #[cfg(feature = "drafts")] Profile::SHACL12_UI],
    replaces: &[],
    close_to: &[],
}];
