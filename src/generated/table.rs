// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Profile, record::Record};

/// The address that our own profiles start with.
pub(crate) const BASE: &str = "https://ekgf.org/conformance-profiles/";

/// The records in the order of their numbers: the drafts of all groups last.
static LISTS: &[&[Record]] = &[
    super::profiles_rdf::RECORDS,
    super::profiles_entailment::RECORDS,
    super::profiles_entailment_2::RECORDS,
    super::profiles_owl_language::RECORDS,
    super::profiles_owl_semantics::RECORDS,
    super::profiles_sparql_query::RECORDS,
    super::profiles_sparql_results::RECORDS,
    super::profiles_sparql_protocols::RECORDS,
    super::profiles_shacl::RECORDS,
    super::profiles_rules::RECORDS,
    super::profiles_rdf_syntax::RECORDS,
    super::profiles_owl_syntax::RECORDS,
    super::profiles_lpg_standards::RECORDS,
    super::profiles_lpg_community::RECORDS,
    super::profiles_compatibility::RECORDS,
    #[cfg(feature = "drafts")]
    super::profiles_rdf::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_entailment::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_entailment_2::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_owl_semantics::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_sparql_query::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_sparql_results::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_sparql_protocols::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_shacl::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_shacl_2::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_rules::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_datalog::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_n3::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_rdf_syntax::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_lpg_community::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_lpg_formats::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_lpg_products::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_compatibility::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_skos::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_dcmi::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_datasets_and_profiles::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_dprod::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_provenance::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_policies::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_test_results::DRAFTS,
    #[cfg(feature = "drafts")]
    super::profiles_fibo::DRAFTS,
];

/// Every profile, in the order of `profiles.ttl`.
static ALL: &[Profile] = &[
    Profile::RDF11,
    #[cfg(feature = "drafts")]
    Profile::RDF12_BASIC,
    #[cfg(feature = "drafts")]
    Profile::RDF12,
    #[cfg(feature = "drafts")]
    Profile::RDF_STAR_2021,
    Profile::SIMPLE_ENTAILMENT,
    Profile::RDF_ENTAILMENT,
    Profile::RDFS,
    Profile::D_ENTAILMENT,
    Profile::RDF11_SIMPLE_ENTAILMENT,
    Profile::RDF11_RDF_ENTAILMENT,
    Profile::RDFS11,
    #[cfg(feature = "drafts")]
    Profile::RDF12_SIMPLE_ENTAILMENT,
    #[cfg(feature = "drafts")]
    Profile::RDF12_RDF_ENTAILMENT,
    #[cfg(feature = "drafts")]
    Profile::RDFS12,
    #[cfg(feature = "drafts")]
    Profile::RDFS_PLUS,
    Profile::DATATYPES_RDF11,
    #[cfg(feature = "drafts")]
    Profile::DATATYPES_RDF12,
    Profile::DATATYPES_OWL2_RL,
    Profile::OWL2_FULL,
    Profile::OWL2_DL,
    Profile::OWL2_EL,
    Profile::OWL2_QL,
    Profile::OWL2_RL,
    Profile::OWL2_DIRECT_SEMANTICS,
    Profile::OWL2_RDF_BASED_SEMANTICS,
    Profile::OWL2_RL_RDF_RULES,
    #[cfg(feature = "drafts")]
    Profile::OWL2_RL_RDF_RULES_RDFS,
    #[cfg(feature = "drafts")]
    Profile::PD_STAR,
    #[cfg(feature = "drafts")]
    Profile::SPARQL10_QUERY,
    Profile::SPARQL11_QUERY,
    Profile::SPARQL11_UPDATE,
    Profile::SPARQL11_FEDERATED_QUERY,
    Profile::SPARQL11_ENTAILMENT,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_QUERY,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_QUERY_BASIC,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_UPDATE,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_FEDERATED_QUERY,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_ENTAILMENT,
    Profile::SPARQL11_RESULTS_JSON,
    Profile::SPARQL11_RESULTS_CSV_TSV,
    Profile::SPARQL11_RESULTS_XML,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_RESULTS_JSON,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_RESULTS_CSV_TSV,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_RESULTS_XML,
    Profile::SPARQL11_PROTOCOL,
    Profile::SPARQL11_SERVICE_DESCRIPTION,
    Profile::SPARQL11_GRAPH_STORE_PROTOCOL,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_PROTOCOL,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_SERVICE_DESCRIPTION,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_GRAPH_STORE_PROTOCOL,
    Profile::SHACL10_CORE,
    Profile::SHACL10_SPARQL,
    Profile::SHACL10_AF,
    Profile::SHACL10_JS,
    #[cfg(feature = "drafts")]
    Profile::SHACL10_COMPACT_SYNTAX,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_CORE,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_SPARQL,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_SPARQL_VALIDATION,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_SPARQL_NODE_EXPR,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_SPARQL_FUNCTIONS,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_NODE_EXPR,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_INFERENCE_RULES,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_PROFILING,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_UI,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_COMPACT_SYNTAX,
    #[cfg(feature = "drafts")]
    Profile::SHACL12_UNION,
    Profile::RIF_CORE,
    Profile::RIF_CORE_ENTAILMENT,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_RL,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_RL_WELL_FORMED,
    #[cfg(feature = "drafts")]
    Profile::SPARQL12_RL_STRATIFIED,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_NONRECURSIVE,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_POSITIVE,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_STRATIFIED,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_STRATIFIED_AGGREGATES,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_BUILT_INS,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_NAMED_GRAPHS,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_N_ARY,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_SKOLEM_TERMS,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_EQUALITY,
    #[cfg(feature = "drafts")]
    Profile::DATALOG_CLASSIC_SYNTAX,
    #[cfg(feature = "drafts")]
    Profile::N3,
    #[cfg(feature = "drafts")]
    Profile::N3_BUILTINS,
    Profile::RDF11_TURTLE,
    #[cfg(feature = "drafts")]
    Profile::RDF12_TURTLE,
    Profile::RDF11_TRIG,
    #[cfg(feature = "drafts")]
    Profile::RDF12_TRIG,
    Profile::RDF11_N_TRIPLES,
    #[cfg(feature = "drafts")]
    Profile::RDF12_N_TRIPLES,
    Profile::RDF11_N_QUADS,
    #[cfg(feature = "drafts")]
    Profile::RDF12_N_QUADS,
    Profile::RDF11_XML,
    #[cfg(feature = "drafts")]
    Profile::RDF12_XML,
    Profile::JSON_LD11,
    Profile::JSON_LD11_API,
    Profile::OWL2_FUNCTIONAL,
    Profile::OWL2_XML,
    Profile::OWL2_MANCHESTER,
    Profile::OWL2_RDF_MAPPING,
    Profile::GQL_2024,
    Profile::GQL_2024_MINIMUM,
    Profile::SQL_PGQ_2023,
    Profile::OPENCYPHER_9,
    Profile::OPENCYPHER_2024_3,
    #[cfg(feature = "drafts")]
    Profile::GREMLIN_3_7,
    Profile::GREMLIN_3_8,
    #[cfg(feature = "drafts")]
    Profile::GREMLIN_4_0,
    #[cfg(feature = "drafts")]
    Profile::GRAPHML_1_1,
    #[cfg(feature = "drafts")]
    Profile::GRAPHSON_1_0,
    #[cfg(feature = "drafts")]
    Profile::GRAPHSON_2_0,
    #[cfg(feature = "drafts")]
    Profile::GRAPHSON_3_0,
    #[cfg(feature = "drafts")]
    Profile::GRAPHSON_4_0,
    #[cfg(feature = "drafts")]
    Profile::GRAPHBINARY_1_0,
    #[cfg(feature = "drafts")]
    Profile::GRAPHBINARY_4_0,
    #[cfg(feature = "drafts")]
    Profile::PG_FORMAT_1_0,
    #[cfg(feature = "drafts")]
    Profile::PG_JSON_1_0,
    #[cfg(feature = "drafts")]
    Profile::PG_JSONL_1_0,
    #[cfg(feature = "drafts")]
    Profile::YARS_PG_5_0,
    #[cfg(feature = "drafts")]
    Profile::JGF_2,
    #[cfg(feature = "drafts")]
    Profile::NEO4J_CYPHER_5,
    #[cfg(feature = "drafts")]
    Profile::NEO4J_CYPHER_25,
    #[cfg(feature = "drafts")]
    Profile::PGQL_2_1,
    #[cfg(feature = "drafts")]
    Profile::GSQL_4_3,
    #[cfg(feature = "drafts")]
    Profile::NEO4J_IMPORT_CSV,
    #[cfg(feature = "drafts")]
    Profile::NEPTUNE_OPENCYPHER_CSV,
    #[cfg(feature = "drafts")]
    Profile::NEPTUNE_GREMLIN_CSV,
    Profile::COMPAT_OWLRL_7_6_2_RDFS,
    Profile::COMPAT_OWLRL_7_6_2_OWLRL,
    Profile::COMPAT_OWLRL_7_6_2_BOTH,
    Profile::COMPAT_PYSHACL_0_40_2,
    Profile::COMPAT_PYSHACL_0_40_2_RDFS,
    Profile::COMPAT_PYSHACL_0_40_2_OWLRL,
    Profile::COMPAT_PYSHACL_0_40_2_BOTH,
    Profile::COMPAT_RDFLIB_7_6_0,
    #[cfg(feature = "drafts")]
    Profile::COMPAT_RDFOX_7_7_DATALOG,
    #[cfg(feature = "drafts")]
    Profile::SKOS,
    #[cfg(feature = "drafts")]
    Profile::DCMI_TERMS_2020,
    #[cfg(feature = "drafts")]
    Profile::DCAT2,
    #[cfg(feature = "drafts")]
    Profile::DCAT3,
    #[cfg(feature = "drafts")]
    Profile::PROF,
    #[cfg(feature = "drafts")]
    Profile::DPROD10,
    #[cfg(feature = "drafts")]
    Profile::PROV_O,
    #[cfg(feature = "drafts")]
    Profile::PROV_CONSTRAINTS,
    #[cfg(feature = "drafts")]
    Profile::ODRL22_CORE,
    #[cfg(feature = "drafts")]
    Profile::ODRL22,
    #[cfg(feature = "drafts")]
    Profile::EARL10,
    #[cfg(feature = "drafts")]
    Profile::FIBO_FND12,
    #[cfg(feature = "drafts")]
    Profile::FIBO_BE11,
    #[cfg(feature = "drafts")]
    Profile::FIBO_FBC10,
    #[cfg(feature = "drafts")]
    Profile::FIBO_IND10,
    #[cfg(feature = "drafts")]
    Profile::FIBO_2026Q3,
];

impl Profile {
    /// All profiles, in the order of the list: by group, and in a group from
    /// general to special. A later version can have more, in another order.
    /// The drafts are there only with the feature `drafts`.
    #[must_use]
    pub const fn all() -> &'static [Self] { ALL }
}

/// The record with this number. Only `Profile` has these numbers.
pub(crate) fn record(number: u16) -> &'static Record {
    let mut rest = usize::from(number);
    for list in LISTS {
        match list.get(rest) {
            Some(record) => return record,
            None => rest -= list.len(),
        }
    }
    unreachable!("every profile has a record")
}
