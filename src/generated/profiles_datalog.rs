// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Group, Iri, Profile, Status, record::Record};

impl Profile {
    /// Datalog built-ins. Filters and calculated values. An extra that goes
    /// with any level above. Each case names its functions.
    pub const DATALOG_BUILT_INS: Self = Self::numbered(69);
    /// Datalog without recursion. Positive rules without a cycle.
    pub const DATALOG_NONRECURSIVE: Self = Self::numbered(65);
    /// Positive Datalog. Recursion, no negation, no functions.
    pub const DATALOG_POSITIVE: Self = Self::numbered(66);
    /// Datalog with stratified negation. Positive Datalog plus "not", without a
    /// cycle through "not".
    pub const DATALOG_STRATIFIED: Self = Self::numbered(67);
    /// Datalog with stratified aggregates. Also count, sum, min, max, avg,
    /// without a cycle through an aggregate.
    pub const DATALOG_STRATIFIED_AGGREGATES: Self = Self::numbered(68);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "datalog-nonrecursive",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-nonrecursive"),
    label: "Datalog without recursion",
    description: "Positive rules without a cycle.",
    group: Group::Datalog,
    status: Status::NoStandard,
    specification: None,
    compatibility: None,
    is_profile_of: &[Profile::DATALOG_POSITIVE],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "datalog-positive",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-positive"),
    label: "Positive Datalog",
    description: "Recursion, no negation, no functions.",
    group: Group::Datalog,
    status: Status::NoStandard,
    specification: None,
    compatibility: None,
    is_profile_of: &[Profile::DATALOG_STRATIFIED],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "datalog-stratified",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-stratified"),
    label: "Datalog with stratified negation",
    description: "Positive Datalog plus \"not\", without a cycle through \"not\".",
    group: Group::Datalog,
    status: Status::NoStandard,
    specification: None,
    compatibility: None,
    is_profile_of: &[Profile::DATALOG_STRATIFIED_AGGREGATES],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "datalog-stratified-aggregates",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-stratified-aggregates"),
    label: "Datalog with stratified aggregates",
    description: "Also count, sum, min, max, avg, without a cycle through an aggregate.",
    group: Group::Datalog,
    status: Status::NoStandard,
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "datalog-built-ins",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-built-ins"),
    label: "Datalog built-ins",
    description: "Filters and calculated values. An extra that goes with any level above. Each case names its functions.",
    group: Group::Datalog,
    status: Status::NoStandard,
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
}];
