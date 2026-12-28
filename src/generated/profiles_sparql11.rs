// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_sparql11::{
        REC_RDF_SPARQL_XMLRES_20130321,
        REC_SPARQL11_ENTAILMENT_20130321,
        REC_SPARQL11_FEDERATED_QUERY_20130321,
        REC_SPARQL11_HTTP_RDF_UPDATE_20130321,
        REC_SPARQL11_PROTOCOL_20130321,
        REC_SPARQL11_QUERY_20130321,
        REC_SPARQL11_RESULTS_CSV_TSV_20130321,
        REC_SPARQL11_RESULTS_JSON_20130321,
        REC_SPARQL11_SERVICE_DESCRIPTION_20130321,
        REC_SPARQL11_UPDATE_20130321,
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
use super::documents_sparql11::REC_RDF_SPARQL_QUERY_20080115;

impl Profile {
    /// SPARQL 1.0 Query. The first version: queries only, without counting,
    /// subqueries and paths. Its tests are over RDF 1.1.
    #[cfg(feature = "drafts")]
    pub const SPARQL10_QUERY: Self = Self::numbered(69);
    /// SPARQL 1.1 Entailment Regimes. Queries whose answers use entailment:
    /// RDF, RDFS, D, OWL Direct, OWL RDF-Based and RIF Core. A test also names
    /// its regime.
    pub const SPARQL11_ENTAILMENT: Self = Self::numbered(27);
    /// SPARQL 1.1 Federated Query. SERVICE.
    pub const SPARQL11_FEDERATED_QUERY: Self = Self::numbered(25);
    /// SPARQL 1.1 Graph Store HTTP Protocol. Read and change whole graphs over
    /// HTTP. The W3C short name is sparql11-http-rdf-update.
    pub const SPARQL11_GRAPH_STORE_PROTOCOL: Self = Self::numbered(26);
    /// SPARQL 1.1 Protocol. Queries and updates over HTTP.
    pub const SPARQL11_PROTOCOL: Self = Self::numbered(23);
    /// SPARQL 1.1 Query. SELECT, ASK, CONSTRUCT and DESCRIBE.
    pub const SPARQL11_QUERY: Self = Self::numbered(18);
    /// SPARQL 1.1 results in CSV and TSV. Results of SELECT in CSV and TSV.
    pub const SPARQL11_RESULTS_CSV_TSV: Self = Self::numbered(21);
    /// SPARQL 1.1 results in JSON. Results of SELECT and ASK in JSON.
    pub const SPARQL11_RESULTS_JSON: Self = Self::numbered(20);
    /// SPARQL 1.1 results in XML. Results of SELECT and ASK in XML.
    pub const SPARQL11_RESULTS_XML: Self = Self::numbered(22);
    /// SPARQL 1.1 Service Description. What an endpoint says about itself, in
    /// RDF.
    pub const SPARQL11_SERVICE_DESCRIPTION: Self = Self::numbered(24);
    /// SPARQL 1.1 Update. Changes to a graph store.
    pub const SPARQL11_UPDATE: Self = Self::numbered(19);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "sparql11-query",
    iri: Iri::new("http://www.w3.org/ns/sparql-service-description#SPARQL11Query"),
    label: "SPARQL 1.1 Query",
    description: "SELECT, ASK, CONSTRUCT and DESCRIBE.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_QUERY_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-query-20130321/"))),
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::SPARQL12_QUERY_BASIC],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-update",
    iri: Iri::new("http://www.w3.org/ns/sparql-service-description#SPARQL11Update"),
    label: "SPARQL 1.1 Update",
    description: "Changes to a graph store.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_UPDATE_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-update-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL11_QUERY],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-results-json",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-results-json"),
    label: "SPARQL 1.1 results in JSON",
    description: "Results of SELECT and ASK in JSON.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_RESULTS_JSON_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-results-json-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-results-csv-tsv",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-results-csv-tsv"),
    label: "SPARQL 1.1 results in CSV and TSV",
    description: "Results of SELECT in CSV and TSV.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_RESULTS_CSV_TSV_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-results-csv-tsv-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-results-xml",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-results-xml"),
    label: "SPARQL 1.1 results in XML",
    description: "Results of SELECT and ASK in XML.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_RDF_SPARQL_XMLRES_20130321, Iri::new("https://www.w3.org/TR/2013/REC-rdf-sparql-XMLres-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-protocol"),
    label: "SPARQL 1.1 Protocol",
    description: "Queries and updates over HTTP.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_PROTOCOL_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-protocol-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-service-description",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-service-description"),
    label: "SPARQL 1.1 Service Description",
    description: "What an endpoint says about itself, in RDF.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_SERVICE_DESCRIPTION_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-service-description-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-federated-query",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-federated-query"),
    label: "SPARQL 1.1 Federated Query",
    description: "SERVICE.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_FEDERATED_QUERY_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-federated-query-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL11_QUERY],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-graph-store-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-graph-store-protocol"),
    label: "SPARQL 1.1 Graph Store HTTP Protocol",
    description: "Read and change whole graphs over HTTP. The W3C short name is sparql11-http-rdf-update.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_HTTP_RDF_UPDATE_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-http-rdf-update-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql11-entailment",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-entailment"),
    label: "SPARQL 1.1 Entailment Regimes",
    description: "Queries whose answers use entailment: RDF, RDFS, D, OWL Direct, OWL RDF-Based and RIF Core. A test also names its regime.",
    group: Group::Sparql11,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_SPARQL11_ENTAILMENT_20130321, Iri::new("https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[Profile::SPARQL11_QUERY],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token:         "sparql10-query",
    iri:           Iri::new(
        "http://www.w3.org/ns/sparql-service-description#SPARQL10Query",
    ),
    label:         "SPARQL 1.0 Query",
    description:   "The first version: queries only, without counting, \
                    subqueries and paths. Its tests are over RDF 1.1.",
    group:         Group::Sparql11,
    status:        Status::Recommendation,
    stability:     Stability::Draft,
    options:       &[],
    specification: Some(Specification::new(
        &REC_RDF_SPARQL_QUERY_20080115,
        Iri::new("https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/"),
    )),
    compatibility: None,
    is_profile_of: &[Profile::SPARQL11_QUERY],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[],
}];
