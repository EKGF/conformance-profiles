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

pub(super) static REC_SHACL_20170720: Document = Document {
    title:     "Shapes Constraint Language (SHACL)",
    version:   Some("1.0"),
    date:      Some(Date::new(2017, Some(7), Some(20))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static NOTE_SHACL_AF_20170608: Document = Document {
    title:     "SHACL Advanced Features",
    version:   None,
    date:      Some(Date::new(2017, Some(6), Some(8))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static NOTE_SHACL_JS_20170608: Document = Document {
    title:     "SHACL JavaScript Extensions",
    version:   None,
    date:      Some(Date::new(2017, Some(6), Some(8))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static W3C_GITHUB_IO_SHACL_SHACL_COMPACT_SYNTAX: Document =
    Document {
        title:     "SHACL Compact Syntax",
        version:   None,
        date:      Some(Date::new(2018, Some(1), Some(9))),
        publisher: Publisher::ShaclCommunityGroup,
        access:    Access::Free,
    };

impl Profile {
    /// SHACL Advanced Features. Custom targets, annotation properties,
    /// functions, node expressions, expression constraints and rules.
    pub const SHACL10_AF: Self = Self::numbered(51);
    /// SHACL Compact Syntax. A short text form for a part of SHACL Core.
    /// Started by the W3C working group and continued by the SHACL Community
    /// Group.
    pub const SHACL10_COMPACT_SYNTAX: Self = Self::numbered(53);
    /// SHACL 1.0 Core. Part 1 of the specification: targets, shapes,
    /// constraints, paths and the validation report.
    pub const SHACL10_CORE: Self = Self::numbered(49);
    /// SHACL JavaScript Extensions. Constraints, functions, rules and targets
    /// in JavaScript.
    pub const SHACL10_JS: Self = Self::numbered(52);
    /// SHACL 1.0 SPARQL. Part 2 of the specification: all of SHACL Core plus
    /// constraints and constraint components in SPARQL.
    pub const SHACL10_SPARQL: Self = Self::numbered(50);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "shacl10-core",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-core"),
    label: "SHACL 1.0 Core",
    description: "Part 1 of the specification: targets, shapes, constraints, paths and the validation report.",
    group: Group::Shacl10,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SHACL_20170720, Iri::new("https://www.w3.org/TR/2017/REC-shacl-20170720/#core-components"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl10-sparql",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-sparql"),
    label: "SHACL 1.0 SPARQL",
    description: "Part 2 of the specification: all of SHACL Core plus constraints and constraint components in SPARQL.",
    group: Group::Shacl10,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SHACL_20170720, Iri::new("https://www.w3.org/TR/2017/REC-shacl-20170720/#sparql-constraints"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL10_CORE],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl10-af",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-af"),
    label: "SHACL Advanced Features",
    description: "Custom targets, annotation properties, functions, node expressions, expression constraints and rules.",
    group: Group::Shacl10,
    status: Status::Note,
    specification: Some(Specification::new(&NOTE_SHACL_AF_20170608, Iri::new("https://www.w3.org/TR/2017/NOTE-shacl-af-20170608/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL10_SPARQL],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl10-js",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-js"),
    label: "SHACL JavaScript Extensions",
    description: "Constraints, functions, rules and targets in JavaScript.",
    group: Group::Shacl10,
    status: Status::Note,
    specification: Some(Specification::new(&NOTE_SHACL_JS_20170608, Iri::new("https://www.w3.org/TR/2017/NOTE-shacl-js-20170608/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SHACL10_CORE],
    parts: &[],
    close_to: &[],
},Record {
    token: "shacl10-compact-syntax",
    iri: Iri::new("https://ekgf.org/conformance-profiles/shacl10-compact-syntax"),
    label: "SHACL Compact Syntax",
    description: "A short text form for a part of SHACL Core. Started by the W3C working group and continued by the SHACL Community Group.",
    group: Group::Shacl10,
    status: Status::CommunityGroupReport,
    specification: Some(Specification::new(&W3C_GITHUB_IO_SHACL_SHACL_COMPACT_SYNTAX, Iri::new("https://w3c.github.io/shacl/shacl-compact-syntax/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
}];
