// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_sparql_query::{
        REC_SPARQL11_ENTAILMENT_20130321,
        REC_SPARQL11_FEDERATED_QUERY_20130321,
        REC_SPARQL11_QUERY_20130321,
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
use super::documents_sparql_query::REC_RDF_SPARQL_QUERY_20080115;
#[cfg(feature = "drafts")]
use super::documents_sparql_query::WD_SPARQL12_ENTAILMENT_20261217;
#[cfg(feature = "drafts")]
use super::documents_sparql_query::WD_SPARQL12_FEDERATED_QUERY_20260423;
#[cfg(feature = "drafts")]
use super::documents_sparql_query::WD_SPARQL12_QUERY_20261222;
#[cfg(feature = "drafts")]
use super::documents_sparql_query::WD_SPARQL12_UPDATE_20261222;

impl Profile {
    /// SPARQL 1.0 Query. The first version: queries only, without counting,
    /// subqueries and paths. Its tests are over RDF 1.1.
    #[cfg(feature = "drafts")]
    pub const SPARQL10_QUERY: Self = Self::numbered(69);
    /// SPARQL 1.1 Entailment Regimes. Queries whose answers use entailment:
    /// RDF, RDFS, D, OWL Direct, OWL RDF-Based and RIF Core. A test also names
    /// its regime.
    pub const SPARQL11_ENTAILMENT: Self = Self::numbered(21);
    /// SPARQL 1.1 Federated Query. SERVICE.
    pub const SPARQL11_FEDERATED_QUERY: Self = Self::numbered(20);
    /// SPARQL 1.1 Query. SELECT, ASK, CONSTRUCT and DESCRIBE.
    pub const SPARQL11_QUERY: Self = Self::numbered(18);
    /// SPARQL 1.1 Update. Changes to a graph store.
    pub const SPARQL11_UPDATE: Self = Self::numbered(19);
    /// SPARQL 1.2 Entailment Regimes. The same regimes and IRIs as in 1.1.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_ENTAILMENT: Self = Self::numbered(74);
    /// SPARQL 1.2 Federated Query. SERVICE.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_FEDERATED_QUERY: Self = Self::numbered(73);
    /// SPARQL 1.2 Query. SPARQL 1.1 Query plus triple terms, base direction and
    /// more. Version label "1.2".
    #[cfg(feature = "drafts")]
    pub const SPARQL12_QUERY: Self = Self::numbered(70);
    /// SPARQL 1.2 Query, basic. Without triple terms, and without triple
    /// patterns inside a triple pattern. Version label "1.2-basic".
    #[cfg(feature = "drafts")]
    pub const SPARQL12_QUERY_BASIC: Self = Self::numbered(71);
    /// SPARQL 1.2 Update. Changes to a graph store.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_UPDATE: Self = Self::numbered(72);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "sparql11-query",
    iri: Iri::new("http://www.w3.org/ns/sparql-service-description#SPARQL11Query"),
    label: "SPARQL 1.1 Query",
    description: "SELECT, ASK, CONSTRUCT and DESCRIBE.",
    group: Group::SparqlQuery,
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
    group: Group::SparqlQuery,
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
    token: "sparql11-federated-query",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-federated-query"),
    label: "SPARQL 1.1 Federated Query",
    description: "SERVICE.",
    group: Group::SparqlQuery,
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
    token: "sparql11-entailment",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-entailment"),
    label: "SPARQL 1.1 Entailment Regimes",
    description: "Queries whose answers use entailment: RDF, RDFS, D, OWL Direct, OWL RDF-Based and RIF Core. A test also names its regime.",
    group: Group::SparqlQuery,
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
    token: "sparql10-query",
    iri: Iri::new("http://www.w3.org/ns/sparql-service-description#SPARQL10Query"),
    label: "SPARQL 1.0 Query",
    description: "The first version: queries only, without counting, subqueries and paths. Its tests are over RDF 1.1.",
    group: Group::SparqlQuery,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_RDF_SPARQL_QUERY_20080115, Iri::new("https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/"))),
    compatibility: None,
    is_profile_of: &[Profile::SPARQL11_QUERY],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-query",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-query"),
    label: "SPARQL 1.2 Query",
    description: "SPARQL 1.1 Query plus triple terms, base direction and more. Version label \"1.2\".",
    group: Group::SparqlQuery,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_QUERY_20261222, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-query-20261222/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-query-basic",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-query-basic"),
    label: "SPARQL 1.2 Query, basic",
    description: "Without triple terms, and without triple patterns inside a triple pattern. Version label \"1.2-basic\".",
    group: Group::SparqlQuery,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_QUERY_20261222, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-query-20261222/"))),
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::SPARQL12_QUERY],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-update",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-update"),
    label: "SPARQL 1.2 Update",
    description: "Changes to a graph store.",
    group: Group::SparqlQuery,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_UPDATE_20261222, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-update-20261222/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SPARQL12_QUERY],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-federated-query",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-federated-query"),
    label: "SPARQL 1.2 Federated Query",
    description: "SERVICE.",
    group: Group::SparqlQuery,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_FEDERATED_QUERY_20260423, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-federated-query-20260423/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SPARQL12_QUERY],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-entailment",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-entailment"),
    label: "SPARQL 1.2 Entailment Regimes",
    description: "The same regimes and IRIs as in 1.1.",
    group: Group::SparqlQuery,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_ENTAILMENT_20261217, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-entailment-20261217/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[#[cfg(feature = "drafts")] Profile::SPARQL12_QUERY],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
