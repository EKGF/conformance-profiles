// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_sparql_protocols::{
        REC_SPARQL11_HTTP_RDF_UPDATE_20130321,
        REC_SPARQL11_PROTOCOL_20130321,
        REC_SPARQL11_SERVICE_DESCRIPTION_20130321,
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
use super::documents_sparql_protocols::WD_SPARQL12_GRAPH_STORE_PROTOCOL_20261119;
#[cfg(feature = "drafts")]
use super::documents_sparql_protocols::WD_SPARQL12_PROTOCOL_20261225;
#[cfg(feature = "drafts")]
use super::documents_sparql_protocols::WD_SPARQL12_SERVICE_DESCRIPTION_20261202;

impl Profile {
    /// SPARQL 1.1 Graph Store HTTP Protocol. Read and change whole graphs over
    /// HTTP. The W3C short name is sparql11-http-rdf-update.
    pub const SPARQL11_GRAPH_STORE_PROTOCOL: Self = Self::numbered(27);
    /// SPARQL 1.1 Protocol. Queries and updates over HTTP.
    pub const SPARQL11_PROTOCOL: Self = Self::numbered(25);
    /// SPARQL 1.1 Service Description. What an endpoint says about itself, in
    /// RDF.
    pub const SPARQL11_SERVICE_DESCRIPTION: Self = Self::numbered(26);
    /// SPARQL 1.2 Graph Store Protocol. Whole graphs over HTTP.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_GRAPH_STORE_PROTOCOL: Self = Self::numbered(80);
    /// SPARQL 1.2 Protocol. Queries and updates over HTTP.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_PROTOCOL: Self = Self::numbered(78);
    /// SPARQL 1.2 Service Description. What an endpoint says about itself.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_SERVICE_DESCRIPTION: Self = Self::numbered(79);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "sparql11-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-protocol"),
    label: "SPARQL 1.1 Protocol",
    description: "Queries and updates over HTTP.",
    group: Group::SparqlProtocols,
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
    group: Group::SparqlProtocols,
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
    token: "sparql11-graph-store-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-graph-store-protocol"),
    label: "SPARQL 1.1 Graph Store HTTP Protocol",
    description: "Read and change whole graphs over HTTP. The W3C short name is sparql11-http-rdf-update.",
    group: Group::SparqlProtocols,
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
}];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "sparql12-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-protocol"),
    label: "SPARQL 1.2 Protocol",
    description: "Queries and updates over HTTP.",
    group: Group::SparqlProtocols,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_PROTOCOL_20261225, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-protocol-20261225/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-service-description",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-service-description"),
    label: "SPARQL 1.2 Service Description",
    description: "What an endpoint says about itself.",
    group: Group::SparqlProtocols,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_SERVICE_DESCRIPTION_20261202, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-service-description-20261202/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-graph-store-protocol",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-graph-store-protocol"),
    label: "SPARQL 1.2 Graph Store Protocol",
    description: "Whole graphs over HTTP.",
    group: Group::SparqlProtocols,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_GRAPH_STORE_PROTOCOL_20261119, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-graph-store-protocol-20261119/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
