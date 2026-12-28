// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_shacl10::{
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
use super::documents_shacl10::W3C_GITHUB_IO_SHACL_SHACL_COMPACT_SYNTAX;

impl Profile {
    /// SHACL Advanced Features. Custom targets, annotation properties,
    /// functions, node expressions, expression constraints and rules.
    pub const SHACL10_AF: Self = Self::numbered(30);
    /// SHACL Compact Syntax. A short text form for a part of SHACL Core.
    /// Started by the W3C working group and continued by the SHACL Community
    /// Group. The working group lists a version for SHACL 1.2 as abandoned.
    #[cfg(feature = "drafts")]
    pub const SHACL10_COMPACT_SYNTAX: Self = Self::numbered(80);
    /// SHACL 1.0 Core. Part 1 of the specification: targets, shapes,
    /// constraints, paths and the validation report.
    pub const SHACL10_CORE: Self = Self::numbered(28);
    /// SHACL JavaScript Extensions. Constraints, functions, rules and targets
    /// in JavaScript.
    pub const SHACL10_JS: Self = Self::numbered(31);
    /// SHACL 1.0 SPARQL. Part 2 of the specification: all of SHACL Core plus
    /// constraints and constraint components in SPARQL.
    pub const SHACL10_SPARQL: Self = Self::numbered(29);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "shacl10-core",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-core"),
    label: "SHACL 1.0 Core",
    description: "Part 1 of the specification: targets, shapes, constraints, paths and the validation report.",
    group: Group::Shacl10,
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
    group: Group::Shacl10,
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
    group: Group::Shacl10,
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
    group: Group::Shacl10,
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
    token:         "shacl10-compact-syntax",
    iri:           Iri::new(
        "https://ekgf.org/conformance-profiles/shacl10-compact-syntax",
    ),
    label:         "SHACL Compact Syntax",
    description:   "A short text form for a part of SHACL Core. Started by \
                    the W3C working group and continued by the SHACL \
                    Community Group. The working group lists a version for \
                    SHACL 1.2 as abandoned.",
    group:         Group::Shacl10,
    status:        Status::CommunityGroupReport,
    stability:     Stability::Draft,
    options:       &[],
    specification: Some(Specification::new(
        &W3C_GITHUB_IO_SHACL_SHACL_COMPACT_SYNTAX,
        Iri::new("https://w3c.github.io/shacl/shacl-compact-syntax/"),
    )),
    compatibility: None,
    is_profile_of: &[],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[],
}];
