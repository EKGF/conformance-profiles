// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Group, Iri, Profile, Stability, Status, record::Record};

impl Profile {
    /// Datalog built-ins. Filters and calculated values. An extra that goes
    /// with any level above. Each case names its functions.
    #[cfg(feature = "drafts")]
    pub const DATALOG_BUILT_INS: Self = Self::numbered(100);
    /// Classic syntax for Datalog. Rules as text in the style of Prolog, such
    /// as p(X) :- q(X, Y). A way to write rules, and not a level.
    #[cfg(feature = "drafts")]
    pub const DATALOG_CLASSIC_SYNTAX: Self = Self::numbered(105);
    /// Datalog with equality. owl:sameAs means that two names are for one
    /// thing, so each fact about one is also a fact about the other. An extra
    /// that a product turns on.
    #[cfg(feature = "drafts")]
    pub const DATALOG_EQUALITY: Self = Self::numbered(104);
    /// Datalog with named graphs. Rules that read or write facts in a named
    /// graph of RDF. An extra that goes with any level above.
    #[cfg(feature = "drafts")]
    pub const DATALOG_NAMED_GRAPHS: Self = Self::numbered(101);
    /// Datalog without recursion. Positive rules without a cycle.
    #[cfg(feature = "drafts")]
    pub const DATALOG_NONRECURSIVE: Self = Self::numbered(96);
    /// Datalog with predicates of any arity. Facts with any number of terms,
    /// and not only the two or three that RDF needs. An extra that goes with
    /// any level above.
    #[cfg(feature = "drafts")]
    pub const DATALOG_N_ARY: Self = Self::numbered(102);
    /// Positive Datalog. Recursion, no negation, no functions.
    #[cfg(feature = "drafts")]
    pub const DATALOG_POSITIVE: Self = Self::numbered(97);
    /// Datalog with Skolem terms. Rules that make a new thing from known
    /// things. The same known things always give the same new thing. An extra
    /// that goes with any level above.
    #[cfg(feature = "drafts")]
    pub const DATALOG_SKOLEM_TERMS: Self = Self::numbered(103);
    /// Datalog with stratified negation. Positive Datalog plus "not", without a
    /// cycle through "not".
    #[cfg(feature = "drafts")]
    pub const DATALOG_STRATIFIED: Self = Self::numbered(98);
    /// Datalog with stratified aggregates. Also count, sum, min, max, avg,
    /// without a cycle through an aggregate.
    #[cfg(feature = "drafts")]
    pub const DATALOG_STRATIFIED_AGGREGATES: Self = Self::numbered(99);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "datalog-nonrecursive",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-nonrecursive"),
    label: "Datalog without recursion",
    description: "Positive rules without a cycle.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::DATALOG_POSITIVE],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-positive",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-positive"),
    label: "Positive Datalog",
    description: "Recursion, no negation, no functions.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::DATALOG_STRATIFIED],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-stratified",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-stratified"),
    label: "Datalog with stratified negation",
    description: "Positive Datalog plus \"not\", without a cycle through \"not\".",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::DATALOG_STRATIFIED_AGGREGATES],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-stratified-aggregates",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-stratified-aggregates"),
    label: "Datalog with stratified aggregates",
    description: "Also count, sum, min, max, avg, without a cycle through an aggregate.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-built-ins",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-built-ins"),
    label: "Datalog built-ins",
    description: "Filters and calculated values. An extra that goes with any level above. Each case names its functions.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-named-graphs",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-named-graphs"),
    label: "Datalog with named graphs",
    description: "Rules that read or write facts in a named graph of RDF. An extra that goes with any level above.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-n-ary",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-n-ary"),
    label: "Datalog with predicates of any arity",
    description: "Facts with any number of terms, and not only the two or three that RDF needs. An extra that goes with any level above.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-skolem-terms",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-skolem-terms"),
    label: "Datalog with Skolem terms",
    description: "Rules that make a new thing from known things. The same known things always give the same new thing. An extra that goes with any level above.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-equality",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-equality"),
    label: "Datalog with equality",
    description: "owl:sameAs means that two names are for one thing, so each fact about one is also a fact about the other. An extra that a product turns on.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "datalog-classic-syntax",
    iri: Iri::new("https://ekgf.org/conformance-profiles/datalog-classic-syntax"),
    label: "Classic syntax for Datalog",
    description: "Rules as text in the style of Prolog, such as p(X) :- q(X, Y). A way to write rules, and not a level.",
    group: Group::Datalog,
    status: Status::NoStandard,
    stability: Stability::Draft,
    options: &[],
    specification: None,
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
