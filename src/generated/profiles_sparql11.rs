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

pub(super) static REC_SPARQL11_QUERY_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Language",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_UPDATE_20130321: Document = Document {
    title:     "SPARQL 1.1 Update",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_RESULTS_JSON_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Results JSON Format",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_RESULTS_CSV_TSV_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Results CSV and TSV Formats",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_RDF_SPARQL_XMLRES_20130321: Document = Document {
    title:     "SPARQL Query Results XML Format",
    version:   Some("second edition"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_PROTOCOL_20130321: Document = Document {
    title:     "SPARQL 1.1 Protocol",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_SERVICE_DESCRIPTION_20130321: Document =
    Document {
        title:     "SPARQL 1.1 Service Description",
        version:   Some("1.1"),
        date:      Some(Date::new(2013, Some(3), Some(21))),
        publisher: Publisher::W3c,
        access:    Access::Free,
    };

pub(super) static REC_SPARQL11_FEDERATED_QUERY_20130321: Document = Document {
    title:     "SPARQL 1.1 Federated Query",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_HTTP_RDF_UPDATE_20130321: Document = Document {
    title:     "SPARQL 1.1 Graph Store HTTP Protocol",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_ENTAILMENT_20130321: Document = Document {
    title:     "SPARQL 1.1 Entailment Regimes",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

impl Profile {
    /// SPARQL 1.1 Entailment Regimes. Queries whose answers use entailment:
    /// RDF, RDFS, D, OWL Direct, OWL RDF-Based and RIF Core. A test also names
    /// its regime.
    pub const SPARQL11_ENTAILMENT: Self = Self::numbered(36);
    /// SPARQL 1.1 Federated Query. SERVICE.
    pub const SPARQL11_FEDERATED_QUERY: Self = Self::numbered(34);
    /// SPARQL 1.1 Graph Store HTTP Protocol. Read and change whole graphs over
    /// HTTP. The W3C short name is sparql11-http-rdf-update.
    pub const SPARQL11_GRAPH_STORE_PROTOCOL: Self = Self::numbered(35);
    /// SPARQL 1.1 Protocol. Queries and updates over HTTP.
    pub const SPARQL11_PROTOCOL: Self = Self::numbered(32);
    /// SPARQL 1.1 Query. SELECT, ASK, CONSTRUCT and DESCRIBE.
    pub const SPARQL11_QUERY: Self = Self::numbered(27);
    /// SPARQL 1.1 results in CSV and TSV. Results of SELECT in CSV and TSV.
    pub const SPARQL11_RESULTS_CSV_TSV: Self = Self::numbered(30);
    /// SPARQL 1.1 results in JSON. Results of SELECT and ASK in JSON.
    pub const SPARQL11_RESULTS_JSON: Self = Self::numbered(29);
    /// SPARQL 1.1 results in XML. Results of SELECT and ASK in XML.
    pub const SPARQL11_RESULTS_XML: Self = Self::numbered(31);
    /// SPARQL 1.1 Service Description. What an endpoint says about itself, in
    /// RDF.
    pub const SPARQL11_SERVICE_DESCRIPTION: Self = Self::numbered(33);
    /// SPARQL 1.1 Update. Changes to a graph store.
    pub const SPARQL11_UPDATE: Self = Self::numbered(28);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "sparql11-query",
    iri: Iri::new("http://www.w3.org/ns/sparql-service-description#SPARQL11Query"),
    label: "SPARQL 1.1 Query",
    description: "SELECT, ASK, CONSTRUCT and DESCRIBE.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_QUERY_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-query-20130321/"))),
    compatibility: None,
    is_profile_of: &[Profile::SPARQL12_QUERY_BASIC],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-update",
    iri: Iri::new("http://www.w3.org/ns/sparql-service-description#SPARQL11Update"),
    label: "SPARQL 1.1 Update",
    description: "Changes to a graph store.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_UPDATE_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-update-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL11_QUERY],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-results-json",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-results-json"),
    label: "SPARQL 1.1 results in JSON",
    description: "Results of SELECT and ASK in JSON.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_RESULTS_JSON_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-results-json-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-results-csv-tsv",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-results-csv-tsv"),
    label: "SPARQL 1.1 results in CSV and TSV",
    description: "Results of SELECT in CSV and TSV.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_RESULTS_CSV_TSV_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-results-csv-tsv-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-results-xml",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-results-xml"),
    label: "SPARQL 1.1 results in XML",
    description: "Results of SELECT and ASK in XML.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_RDF_SPARQL_XMLRES_20130321, Iri::new("https://www.w3.org/TR/2013/REC-rdf-sparql-XMLres-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-protocol"),
    label: "SPARQL 1.1 Protocol",
    description: "Queries and updates over HTTP.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_PROTOCOL_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-protocol-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-service-description",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-service-description"),
    label: "SPARQL 1.1 Service Description",
    description: "What an endpoint says about itself, in RDF.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_SERVICE_DESCRIPTION_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-service-description-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-federated-query",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-federated-query"),
    label: "SPARQL 1.1 Federated Query",
    description: "SERVICE.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_FEDERATED_QUERY_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-federated-query-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL11_QUERY],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-graph-store-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-graph-store-protocol"),
    label: "SPARQL 1.1 Graph Store HTTP Protocol",
    description: "Read and change whole graphs over HTTP. The W3C short name is sparql11-http-rdf-update.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_HTTP_RDF_UPDATE_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-http-rdf-update-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "sparql11-entailment",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-entailment"),
    label: "SPARQL 1.1 Entailment Regimes",
    description: "Queries whose answers use entailment: RDF, RDFS, D, OWL Direct, OWL RDF-Based and RIF Core. A test also names its regime.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_SPARQL11_ENTAILMENT_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL11_QUERY],
    parts: &[],
    close_to: &[],
}];
