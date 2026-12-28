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

pub(super) static WD_SPARQL12_QUERY_20261222: Document = Document {
    title:     "SPARQL 1.2 Query Language",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_UPDATE_20261222: Document = Document {
    title:     "SPARQL 1.2 Update",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_RESULTS_JSON_20261217: Document = Document {
    title:     "SPARQL 1.2 Query Results JSON Format",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(17))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_RESULTS_CSV_TSV_20261119: Document = Document {
    title:     "SPARQL 1.2 Query Results CSV and TSV Formats",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(11), Some(19))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_RESULTS_XML_20261210: Document = Document {
    title:     "SPARQL 1.2 Query Results XML Format",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(10))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_PROTOCOL_20261225: Document = Document {
    title:     "SPARQL 1.2 Protocol",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_SERVICE_DESCRIPTION_20261202: Document =
    Document {
        title:     "SPARQL 1.2 Service Description",
        version:   Some("1.2"),
        date:      Some(Date::new(2026, Some(12), Some(2))),
        publisher: Publisher::W3c,
        access:    Access::Free,
    };

pub(super) static WD_SPARQL12_FEDERATED_QUERY_20260423: Document = Document {
    title:     "SPARQL 1.2 Federated Query",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(4), Some(23))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_GRAPH_STORE_PROTOCOL_20261119: Document =
    Document {
        title:     "SPARQL 1.2 Graph Store Protocol",
        version:   Some("1.2"),
        date:      Some(Date::new(2026, Some(11), Some(19))),
        publisher: Publisher::W3c,
        access:    Access::Free,
    };

pub(super) static WD_SPARQL12_ENTAILMENT_20261217: Document = Document {
    title:     "SPARQL 1.2 Entailment Regimes",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(17))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static WD_SPARQL12_RL_20261222: Document = Document {
    title:     "SPARQL 1.2 RL",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(22))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

impl Profile {
    /// SPARQL 1.2 Entailment Regimes. The same regimes and IRIs as in 1.1.
    pub const SPARQL12_ENTAILMENT: Self = Self::numbered(47);
    /// SPARQL 1.2 Federated Query. SERVICE.
    pub const SPARQL12_FEDERATED_QUERY: Self = Self::numbered(45);
    /// SPARQL 1.2 Graph Store Protocol. Whole graphs over HTTP.
    pub const SPARQL12_GRAPH_STORE_PROTOCOL: Self = Self::numbered(46);
    /// SPARQL 1.2 Protocol. Queries and updates over HTTP.
    pub const SPARQL12_PROTOCOL: Self = Self::numbered(43);
    /// SPARQL 1.2 Query. SPARQL 1.1 Query plus triple terms, base direction and
    /// more. Version label "1.2".
    pub const SPARQL12_QUERY: Self = Self::numbered(37);
    /// SPARQL 1.2 Query, basic. Without triple terms, and without triple
    /// patterns inside a triple pattern. Version label "1.2-basic".
    pub const SPARQL12_QUERY_BASIC: Self = Self::numbered(38);
    /// SPARQL 1.2 results in CSV and TSV. Results of SELECT.
    pub const SPARQL12_RESULTS_CSV_TSV: Self = Self::numbered(41);
    /// SPARQL 1.2 results in JSON. Also triple terms and base direction.
    pub const SPARQL12_RESULTS_JSON: Self = Self::numbered(40);
    /// SPARQL 1.2 results in XML. Also triple terms and base direction.
    pub const SPARQL12_RESULTS_XML: Self = Self::numbered(42);
    /// SPARQL 1.2 RL. Rules in a syntax like SPARQL, with recursion, stratified
    /// negation, assignment, grouping and aggregates. Not related to OWL 2 RL.
    pub const SPARQL12_RL: Self = Self::numbered(48);
    /// SPARQL 1.2 Service Description. What an endpoint says about itself.
    pub const SPARQL12_SERVICE_DESCRIPTION: Self = Self::numbered(44);
    /// SPARQL 1.2 Update. Changes to a graph store.
    pub const SPARQL12_UPDATE: Self = Self::numbered(39);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "sparql12-query",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-query"),
    label: "SPARQL 1.2 Query",
    description: "SPARQL 1.1 Query plus triple terms, base direction and more. Version label \"1.2\".",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_QUERY_20261222, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-query-20261222/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-query-basic",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-query-basic"),
    label: "SPARQL 1.2 Query, basic",
    description: "Without triple terms, and without triple patterns inside a triple pattern. Version label \"1.2-basic\".",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_QUERY_20261222, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-query-20261222/"))),
    compatibility: None,
    is_profile_of: &[Profile::SPARQL12_QUERY],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-update",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-update"),
    label: "SPARQL 1.2 Update",
    description: "Changes to a graph store.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_UPDATE_20261222, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-update-20261222/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL12_QUERY],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-results-json",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-results-json"),
    label: "SPARQL 1.2 results in JSON",
    description: "Also triple terms and base direction.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_RESULTS_JSON_20261217, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-results-json-20261217/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-results-csv-tsv",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-results-csv-tsv"),
    label: "SPARQL 1.2 results in CSV and TSV",
    description: "Results of SELECT.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_RESULTS_CSV_TSV_20261119, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-results-csv-tsv-20261119/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-results-xml",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-results-xml"),
    label: "SPARQL 1.2 results in XML",
    description: "Also triple terms and base direction.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_RESULTS_XML_20261210, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-results-xml-20261210/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-protocol"),
    label: "SPARQL 1.2 Protocol",
    description: "Queries and updates over HTTP.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_PROTOCOL_20261225, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-protocol-20261225/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-service-description",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-service-description"),
    label: "SPARQL 1.2 Service Description",
    description: "What an endpoint says about itself.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_SERVICE_DESCRIPTION_20261202, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-service-description-20261202/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-federated-query",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-federated-query"),
    label: "SPARQL 1.2 Federated Query",
    description: "SERVICE.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_FEDERATED_QUERY_20260423, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-federated-query-20260423/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL12_QUERY],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-graph-store-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-graph-store-protocol"),
    label: "SPARQL 1.2 Graph Store Protocol",
    description: "Whole graphs over HTTP.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_GRAPH_STORE_PROTOCOL_20261119, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-graph-store-protocol-20261119/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-entailment",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-entailment"),
    label: "SPARQL 1.2 Entailment Regimes",
    description: "The same regimes and IRIs as in 1.1.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_ENTAILMENT_20261217, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-entailment-20261217/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL12_QUERY],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql12-rl",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-rl"),
    label: "SPARQL 1.2 RL",
    description: "Rules in a syntax like SPARQL, with recursion, stratified negation, assignment, grouping and aggregates. Not related to OWL 2 RL.",
    group: Group::Sparql12,
    status: Status::WorkingDraft,
    specification: Some(Specification::new(&WD_SPARQL12_RL_20261222, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-rl-20261222/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
}];
