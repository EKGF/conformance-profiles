// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{
    Access,
    Date,
    Group,
    Iri,
    Profile,
    Publisher,
    Status,
    record::Record,
    specification::{Document, Specification},
};

pub(super) static WD_SHACL12_CORE_20261217: Document = Document {
    title:     "SHACL 1.2 Core",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(17))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SHACL12_SPARQL_20261119: Document = Document {
    title:     "SHACL 1.2 SPARQL-Related Features",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(19))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SHACL12_NODE_EXPR_20261116: Document = Document {
    title:     "SHACL 1.2 Node Expressions",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(16))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SHACL12_INFERENCE_RULES_20261218: Document = Document {
    title:     "SHACL 1.2 Inference Rules",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(18))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SHACL12_PROFILING_20261215: Document = Document {
    title:     "SHACL 1.2 Profiling",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(15))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SHACL12_UI_20261223: Document = Document {
    title:     "SHACL 1.2 User Interfaces",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(23))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

impl Profile {
    /// SHACL 1.2 Core. Shapes, constraints, paths, simple node expressions,
    /// report.
    pub const SHACL12_CORE: Self = Self::numbered(54);
    /// SHACL 1.2 Inference Rules. Triple rules, SPARQL rules, conditions,
    /// layers and order, and rule templates.
    pub const SHACL12_INFERENCE_RULES: Self = Self::numbered(57);
    /// SHACL 1.2 Node Expressions. Functions that compute nodes, and
    /// constraints that use them. Dynamic SHACL is optional.
    pub const SHACL12_NODE_EXPR: Self = Self::numbered(56);
    /// SHACL 1.2 Profiling. How to package shapes and how to describe profiles
    /// of SHACL, with the Profiles Vocabulary.
    pub const SHACL12_PROFILING: Self = Self::numbered(58);
    /// SHACL 1.2 SPARQL-Related Features. Three parts that a processor can have
    /// separately. The W3C test suite calls them SPARQLValidation,
    /// SPARQLNodeExpr and SPARQLCustomFunctions.
    pub const SHACL12_SPARQL: Self = Self::numbered(55);
    /// SHACL 1.2 User Interfaces. Forms and views from shapes.
    pub const SHACL12_UI: Self = Self::numbered(59);
    /// SHACL 1.2, all parts. The six parts of SHACL 1.2 together. There is no
    /// single specification document. SPARQL 1.2 RL is not one of the parts.
    pub const SHACL12_UNION: Self = Self::numbered(60);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "shacl12-core",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/core"),
    label: "SHACL 1.2 Core",
    description: "Shapes, constraints, paths, simple node expressions, report.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SHACL12_CORE_20261217, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-core-20261217/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl12-sparql",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/sparql"),
    label: "SHACL 1.2 SPARQL-Related Features",
    description: "Three parts that a processor can have separately. The W3C test suite calls them SPARQLValidation, SPARQLNodeExpr and SPARQLCustomFunctions.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SHACL12_SPARQL_20261119, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-sparql-20261119/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL12_CORE],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl12-node-expr",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/node-expr"),
    label: "SHACL 1.2 Node Expressions",
    description: "Functions that compute nodes, and constraints that use them. Dynamic SHACL is optional.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SHACL12_NODE_EXPR_20261116, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-node-expr-20261116/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL12_CORE],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl12-inference-rules",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/rules"),
    label: "SHACL 1.2 Inference Rules",
    description: "Triple rules, SPARQL rules, conditions, layers and order, and rule templates.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SHACL12_INFERENCE_RULES_20261218, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-inference-rules-20261218/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL12_CORE],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl12-profiling",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/profiling"),
    label: "SHACL 1.2 Profiling",
    description: "How to package shapes and how to describe profiles of SHACL, with the Profiles Vocabulary.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SHACL12_PROFILING_20261215, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-profiling-20261215/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL12_CORE],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl12-ui",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/ui"),
    label: "SHACL 1.2 User Interfaces",
    description: "Forms and views from shapes.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SHACL12_UI_20261223, Iri::new("https://www.w3.org/TR/2026/WD-shacl12-ui-20261223/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl12-union",
    iri: Iri::new("http://www.w3.org/ns/shacl/profile/union"),
    label: "SHACL 1.2, all parts",
    description: "The six parts of SHACL 1.2 together. There is no single specification document. SPARQL 1.2 RL is not one of the parts.",
    group: Group::Shacl12,
    status: Status::WorkingDraft,
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[Profile::SHACL12_CORE, Profile::SHACL12_SPARQL, Profile::SHACL12_NODE_EXPR, Profile::SHACL12_INFERENCE_RULES, Profile::SHACL12_PROFILING, Profile::SHACL12_UI],
    close_to: &[],
}];
