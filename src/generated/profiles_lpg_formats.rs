// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_lpg_formats::GITHUB_COM_JSONGRAPH_JSON_GRAPH_SPECIFICATION;
#[cfg(feature = "drafts")]
use super::documents_lpg_formats::GITHUB_COM_LSZEREMETA_YARSPG_TREE_V5_0_0;
#[cfg(feature = "drafts")]
use super::documents_lpg_formats::GRAPHML_GRAPHDRAWING_ORG_SPECIFICATION_HTML;
#[cfg(feature = "drafts")]
use super::documents_lpg_formats::PG_FORMAT_GITHUB_IO_SPECIFICATION;
#[cfg(feature = "drafts")]
use super::documents_lpg_formats::TINKERPOP_APACHE_ORG_DOCS_3_8_3_DEV_IO;
#[cfg(feature = "drafts")]
use super::documents_lpg_formats::TINKERPOP_APACHE_ORG_DOCS_4_0_0_BETA_4_DEV_IO;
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
    /// GraphBinary 1.0. Binary form of the values of TinkerPop 3, for messages.
    #[cfg(feature = "drafts")]
    pub const GRAPHBINARY_1_0: Self = Self::numbered(115);
    /// GraphBinary 4.0 (beta). The version of TinkerPop 4. It can still change.
    #[cfg(feature = "drafts")]
    pub const GRAPHBINARY_4_0: Self = Self::numbered(116);
    /// GraphML. Graphs in XML. Not only for property graphs: also nested graphs
    /// and hyperedges. The schema is normative.
    #[cfg(feature = "drafts")]
    pub const GRAPHML_1_1: Self = Self::numbered(110);
    /// GraphSON 1.0. JSON, with or without the Java class of each value. From
    /// Apache TinkerPop.
    #[cfg(feature = "drafts")]
    pub const GRAPHSON_1_0: Self = Self::numbered(111);
    /// GraphSON 2.0. JSON with types for single values. From Apache TinkerPop.
    #[cfg(feature = "drafts")]
    pub const GRAPHSON_2_0: Self = Self::numbered(112);
    /// GraphSON 3.0. JSON with types, also for lists, sets and maps. From
    /// Apache TinkerPop.
    #[cfg(feature = "drafts")]
    pub const GRAPHSON_3_0: Self = Self::numbered(113);
    /// GraphSON 4.0 (beta). The version of TinkerPop 4. It can still change.
    #[cfg(feature = "drafts")]
    pub const GRAPHSON_4_0: Self = Self::numbered(114);
    /// JSON Graph Format 2. Any graph in JSON, with free metadata. It has no
    /// labels and properties as such. The schema calls itself 2.1.
    #[cfg(feature = "drafts")]
    pub const JGF_2: Self = Self::numbered(121);
    /// PG Format 1.0. Property graphs as text. The specification also defines
    /// the data model.
    #[cfg(feature = "drafts")]
    pub const PG_FORMAT_1_0: Self = Self::numbered(117);
    /// PG-JSONL 1.0. The same data model with one JSON object on each line.
    #[cfg(feature = "drafts")]
    pub const PG_JSONL_1_0: Self = Self::numbered(119);
    /// PG-JSON 1.0. The same data model in one JSON document.
    #[cfg(feature = "drafts")]
    pub const PG_JSON_1_0: Self = Self::numbered(118);
    /// YARS-PG 5.0. Property graphs as text, defined by a grammar and an
    /// article.
    #[cfg(feature = "drafts")]
    pub const YARS_PG_5_0: Self = Self::numbered(120);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "graphml-1.1",
    iri: Iri::new("https://ekgf.org/conformance-profiles/graphml-1.1"),
    label: "GraphML",
    description: "Graphs in XML. Not only for property graphs: also nested graphs and hyperedges. The schema is normative.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&GRAPHML_GRAPHDRAWING_ORG_SPECIFICATION_HTML, Iri::new("http://graphml.graphdrawing.org/specification.html"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "graphson-1.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/graphson-1.0"),
    label: "GraphSON 1.0",
    description: "JSON, with or without the Java class of each value. From Apache TinkerPop.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&TINKERPOP_APACHE_ORG_DOCS_3_8_3_DEV_IO, Iri::new("https://tinkerpop.apache.org/docs/3.8.3/dev/io/#graphson-1d0"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "graphson-2.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/graphson-2.0"),
    label: "GraphSON 2.0",
    description: "JSON with types for single values. From Apache TinkerPop.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&TINKERPOP_APACHE_ORG_DOCS_3_8_3_DEV_IO, Iri::new("https://tinkerpop.apache.org/docs/3.8.3/dev/io/#graphson-2d0"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "graphson-3.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/graphson-3.0"),
    label: "GraphSON 3.0",
    description: "JSON with types, also for lists, sets and maps. From Apache TinkerPop.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&TINKERPOP_APACHE_ORG_DOCS_3_8_3_DEV_IO, Iri::new("https://tinkerpop.apache.org/docs/3.8.3/dev/io/#graphson-3d0"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "graphson-4.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/graphson-4.0"),
    label: "GraphSON 4.0 (beta)",
    description: "The version of TinkerPop 4. It can still change.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&TINKERPOP_APACHE_ORG_DOCS_4_0_0_BETA_4_DEV_IO, Iri::new("https://tinkerpop.apache.org/docs/4.0.0-beta.4/dev/io/#graphson-4"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "graphbinary-1.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/graphbinary-1.0"),
    label: "GraphBinary 1.0",
    description: "Binary form of the values of TinkerPop 3, for messages.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&TINKERPOP_APACHE_ORG_DOCS_3_8_3_DEV_IO, Iri::new("https://tinkerpop.apache.org/docs/3.8.3/dev/io/#graphbinary"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "graphbinary-4.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/graphbinary-4.0"),
    label: "GraphBinary 4.0 (beta)",
    description: "The version of TinkerPop 4. It can still change.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&TINKERPOP_APACHE_ORG_DOCS_4_0_0_BETA_4_DEV_IO, Iri::new("https://tinkerpop.apache.org/docs/4.0.0-beta.4/dev/io/#graphbinary"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "pg-format-1.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/pg-format-1.0"),
    label: "PG Format 1.0",
    description: "Property graphs as text. The specification also defines the data model.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&PG_FORMAT_GITHUB_IO_SPECIFICATION, Iri::new("https://pg-format.github.io/specification/#pg-format"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "pg-json-1.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/pg-json-1.0"),
    label: "PG-JSON 1.0",
    description: "The same data model in one JSON document.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&PG_FORMAT_GITHUB_IO_SPECIFICATION, Iri::new("https://pg-format.github.io/specification/#pg-json"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[#[cfg(feature = "drafts")] Profile::PG_FORMAT_1_0],
},Record {
    token: "pg-jsonl-1.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/pg-jsonl-1.0"),
    label: "PG-JSONL 1.0",
    description: "The same data model with one JSON object on each line.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&PG_FORMAT_GITHUB_IO_SPECIFICATION, Iri::new("https://pg-format.github.io/specification/#pg-jsonl"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[#[cfg(feature = "drafts")] Profile::PG_JSON_1_0],
},Record {
    token: "yars-pg-5.0",
    iri: Iri::new("https://ekgf.org/conformance-profiles/yars-pg-5.0"),
    label: "YARS-PG 5.0",
    description: "Property graphs as text, defined by a grammar and an article.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&GITHUB_COM_LSZEREMETA_YARSPG_TREE_V5_0_0, Iri::new("https://github.com/lszeremeta/yarspg/tree/v5.0.0"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "jgf-2",
    iri: Iri::new("https://ekgf.org/conformance-profiles/jgf-2"),
    label: "JSON Graph Format 2",
    description: "Any graph in JSON, with free metadata. It has no labels and properties as such. The schema calls itself 2.1.",
    group: Group::LpgFormats,
    status: Status::CommunitySpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&GITHUB_COM_JSONGRAPH_JSON_GRAPH_SPECIFICATION, Iri::new("https://github.com/jsongraph/json-graph-specification"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
