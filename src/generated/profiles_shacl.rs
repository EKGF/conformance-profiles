// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_shacl::{
        NOTE_SHACL_AF_20170608,
        NOTE_SHACL_JS_20170608,
        REC_SHACL_20170720,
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
use super::documents_shacl::W3C_GITHUB_IO_SHACL_SHACL_COMPACT_SYNTAX;
#[cfg(feature = "drafts")]
use super::documents_shacl::WD_SHACL12_CORE_20261217;
#[cfg(feature = "drafts")]
use super::documents_shacl::WD_SHACL12_INFERENCE_RULES_20261218;
#[cfg(feature = "drafts")]
use super::documents_shacl::WD_SHACL12_NODE_EXPR_20261116;
#[cfg(feature = "drafts")]
use super::documents_shacl::WD_SHACL12_SPARQL_20261119;

impl Profile {
    /// SHACL Advanced Features. Custom targets, annotation properties,
    /// functions, node expressions, expression constraints and rules.
    pub const SHACL10_AF: Self = Self::numbered(30);
    /// SHACL Compact Syntax. A short text form for a part of SHACL Core.
    /// Started by the W3C working group and continued by the SHACL Community
    /// Group. The working group lists a version for SHACL 1.2 as abandoned.
    #[cfg(feature = "drafts")]
    pub const SHACL10_COMPACT_SYNTAX: Self = Self::numbered(81);
    /// SHACL 1.0 Core. Part 1 of the specification: targets, shapes,
    /// constraints, paths and the validation report.
    pub const SHACL10_CORE: Self = Self::numbered(28);
    /// SHACL JavaScript Extensions. Constraints, functions, rules and targets
    /// in JavaScript.
    pub const SHACL10_JS: Self = Self::numbered(31);
    /// SHACL 1.0 SPARQL. Part 2 of the specification: all of SHACL Core plus
    /// constraints and constraint components in SPARQL.
    pub const SHACL10_SPARQL: Self = Self::numbered(29);
    /// SHACL 1.2 Core. Shapes, constraints, paths, simple node expressions,
    /// report.
    #[cfg(feature = "drafts")]
    pub const SHACL12_CORE: Self = Self::numbered(82);
    /// SHACL 1.2 Inference Rules. Triple rules, SPARQL rules, conditions,
    /// layers and order, and rule templates.
    #[cfg(feature = "drafts")]
    pub const SHACL12_INFERENCE_RULES: Self = Self::numbered(88);
    /// SHACL 1.2 Node Expressions. Functions that compute nodes, and
    /// constraints that use them. Dynamic SHACL is optional.
    #[cfg(feature = "drafts")]
    pub const SHACL12_NODE_EXPR: Self = Self::numbered(87);
    /// SHACL 1.2 SPARQL-Related Features. Three parts that a processor can have
    /// separately. The W3C test suite calls them SPARQLValidation,
    /// SPARQLNodeExpr and SPARQLCustomFunctions.
    #[cfg(feature = "drafts")]
    pub const SHACL12_SPARQL: Self = Self::numbered(83);
    /// SHACL 1.2 SPARQL, custom functions. Functions of your own, written in
    /// SPARQL. The specification calls such a product a SPARQL custom function
    /// processor.
    #[cfg(feature = "drafts")]
    pub const SHACL12_SPARQL_FUNCTIONS: Self = Self::numbered(86);
    /// SHACL 1.2 SPARQL, node expressions. Node expressions written as a SPARQL
    /// query or expression. The specification calls such a product a SPARQL
    /// node expression processor.
    #[cfg(feature = "drafts")]
    pub const SHACL12_SPARQL_NODE_EXPR: Self = Self::numbered(85);
    /// SHACL 1.2 SPARQL, validation. Constraints and constraint components
    /// written in SPARQL. The specification calls such a product a SHACL-SPARQL
    /// validation processor.
    #[cfg(feature = "drafts")]
    pub const SHACL12_SPARQL_VALIDATION: Self = Self::numbered(84);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "shacl10-core",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-core"),
    label: "SHACL 1.0 Core",
    description: "Part 1 of the specification: targets, shapes, constraints, paths and the validation report.",
    group: Group::Shacl,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SHACL_20170720, Iri::new("https://www.w3.org/TR/2017/REC-shacl-20170720/#core-components"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl10-sparql",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-sparql"),
    label: "SHACL 1.0 SPARQL",
    description: "Part 2 of the specification: all of SHACL Core plus constraints and constraint components in SPARQL.",
    group: Group::Shacl,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SHACL_20170720, Iri::new("https://www.w3.org/TR/2017/REC-shacl-20170720/#sparql-constraints"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL10_CORE],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl10-af",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-af"),
    label: "SHACL Advanced Features",
    description: "Custom targets, annotation properties, functions, node expressions, expression constraints and rules.",
    group: Group::Shacl,
    status: Status::Note,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&NOTE_SHACL_AF_20170608, Iri::new("https://www.w3.org/TR/2017/NOTE-shacl-af-20170608/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL10_SPARQL],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl10-js",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-js"),
    label: "SHACL JavaScript Extensions",
    description: "Constraints, functions, rules and targets in JavaScript.",
    group: Group::Shacl,
    status: Status::Note,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&NOTE_SHACL_JS_20170608, Iri::new("https://www.w3.org/TR/2017/NOTE-shacl-js-20170608/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL10_CORE],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "shacl10-compact-syntax",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-compact-syntax"),
    label: "SHACL Compact Syntax",
    description: "A short text form for a part of SHACL Core. Started by the W3C working group and continued by the SHACL Community Group. The working group lists a version for SHACL 1.2 as abandoned.",
    group: Group::Shacl,
    status: Status::CommunityGroupReport,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&W3C_GITHUB_IO_SHACL_SHACL_COMPACT_SYNTAX, Iri::new("https://w3c.github.io/shacl/shacl-compact-syntax/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-core",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/core"),
    label: "SHACL 1.2 Core",
    description: "Shapes, constraints, paths, simple node expressions, report.",
    group: Group::Shacl,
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
    group: Group::Shacl,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SHACL12_SPARQL_20261119, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-sparql-20261119/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SHACL12_CORE],
    parts: &[#[cfg(feature = "drafts")] Profile::SHACL12_SPARQL_VALIDATION, #[cfg(feature = "drafts")] Profile::SHACL12_SPARQL_NODE_EXPR, #[cfg(feature = "drafts")] Profile::SHACL12_SPARQL_FUNCTIONS],
    replaces: &[],
    close_to: &[],
},Record {
    token: "shacl12-sparql-validation",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl12-sparql-validation"),
    label: "SHACL 1.2 SPARQL, validation",
    description: "Constraints and constraint components written in SPARQL. The specification calls such a product a SHACL-SPARQL validation processor.",
    group: Group::Shacl,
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
    token: "shacl12-sparql-node-expr",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl12-sparql-node-expr"),
    label: "SHACL 1.2 SPARQL, node expressions",
    description: "Node expressions written as a SPARQL query or expression. The specification calls such a product a SPARQL node expression processor.",
    group: Group::Shacl,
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
    token: "shacl12-sparql-functions",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl12-sparql-functions"),
    label: "SHACL 1.2 SPARQL, custom functions",
    description: "Functions of your own, written in SPARQL. The specification calls such a product a SPARQL custom function processor.",
    group: Group::Shacl,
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
    group: Group::Shacl,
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
    group: Group::Shacl,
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
}];
