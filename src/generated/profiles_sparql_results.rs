// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_sparql_results::{
        REC_RDF_SPARQL_XMLRES_20130321,
        REC_SPARQL11_RESULTS_CSV_TSV_20130321,
        REC_SPARQL11_RESULTS_JSON_20130321,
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
use super::documents_sparql_results::WD_SPARQL12_RESULTS_CSV_TSV_20261119;
#[cfg(feature = "drafts")]
use super::documents_sparql_results::WD_SPARQL12_RESULTS_JSON_20261217;
#[cfg(feature = "drafts")]
use super::documents_sparql_results::WD_SPARQL12_RESULTS_XML_20261210;

impl Profile {
    /// SPARQL 1.1 results in CSV and TSV. Results of SELECT in CSV and TSV.
    pub const SPARQL11_RESULTS_CSV_TSV: Self = Self::numbered(23);
    /// SPARQL 1.1 results in JSON. Results of SELECT and ASK in JSON.
    pub const SPARQL11_RESULTS_JSON: Self = Self::numbered(22);
    /// SPARQL 1.1 results in XML. Results of SELECT and ASK in XML.
    pub const SPARQL11_RESULTS_XML: Self = Self::numbered(24);
    /// SPARQL 1.2 results in CSV and TSV. Results of SELECT.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_RESULTS_CSV_TSV: Self = Self::numbered(76);
    /// SPARQL 1.2 results in JSON. Also triple terms and base direction.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_RESULTS_JSON: Self = Self::numbered(75);
    /// SPARQL 1.2 results in XML. Also triple terms and base direction.
    #[cfg(feature = "drafts")]
    pub const SPARQL12_RESULTS_XML: Self = Self::numbered(77);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "sparql11-results-json",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql11-results-json"),
    label: "SPARQL 1.1 results in JSON",
    description: "Results of SELECT and ASK in JSON.",
    group: Group::SparqlResults,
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
    group: Group::SparqlResults,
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
    group: Group::SparqlResults,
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
}];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "sparql12-results-json",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-results-json"),
    label: "SPARQL 1.2 results in JSON",
    description: "Also triple terms and base direction.",
    group: Group::SparqlResults,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_RESULTS_JSON_20261217, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-results-json-20261217/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-results-csv-tsv",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-results-csv-tsv"),
    label: "SPARQL 1.2 results in CSV and TSV",
    description: "Results of SELECT.",
    group: Group::SparqlResults,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_RESULTS_CSV_TSV_20261119, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-results-csv-tsv-20261119/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "sparql12-results-xml",
    iri: Iri::new("https://ekgf.org/conformance-profiles/sparql12-results-xml"),
    label: "SPARQL 1.2 results in XML",
    description: "Also triple terms and base direction.",
    group: Group::SparqlResults,
    status: Status::WorkingDraft,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&WD_SPARQL12_RESULTS_XML_20261210, Iri::new("https://www.w3.org/TR/2026/WD-sparql12-results-xml-20261210/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
