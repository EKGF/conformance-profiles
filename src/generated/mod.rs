// Made from profiles.ttl by scripts/generate.py. Do not change this file.

//! Code that `scripts/generate.py` makes from `profiles.ttl`.

mod access;
mod documents_compatibility;
#[cfg(feature = "drafts")]
mod documents_datasets_and_profiles;
#[cfg(feature = "drafts")]
mod documents_dcmi;
#[cfg(feature = "drafts")]
mod documents_dprod;
mod documents_entailment;
#[cfg(feature = "drafts")]
mod documents_fibo;
mod documents_lpg_community;
#[cfg(feature = "drafts")]
mod documents_lpg_formats;
#[cfg(feature = "drafts")]
mod documents_lpg_products;
mod documents_lpg_standards;
#[cfg(feature = "drafts")]
mod documents_n3;
mod documents_owl_language;
mod documents_owl_semantics;
mod documents_owl_syntax;
#[cfg(feature = "drafts")]
mod documents_policies;
#[cfg(feature = "drafts")]
mod documents_provenance;
mod documents_rdf;
mod documents_rdf_syntax;
mod documents_rules;
mod documents_shacl;
#[cfg(feature = "drafts")]
mod documents_skos;
mod documents_sparql_protocols;
mod documents_sparql_query;
mod documents_sparql_results;
#[cfg(feature = "drafts")]
mod documents_test_results;
mod group;
mod option_set;
mod product;
mod profiles_compatibility;
#[cfg(feature = "drafts")]
mod profiles_datalog;
#[cfg(feature = "drafts")]
mod profiles_datasets_and_profiles;
#[cfg(feature = "drafts")]
mod profiles_dcmi;
#[cfg(feature = "drafts")]
mod profiles_dprod;
mod profiles_entailment;
mod profiles_entailment_2;
#[cfg(feature = "drafts")]
mod profiles_fibo;
mod profiles_lpg_community;
#[cfg(feature = "drafts")]
mod profiles_lpg_formats;
#[cfg(feature = "drafts")]
mod profiles_lpg_products;
mod profiles_lpg_standards;
#[cfg(feature = "drafts")]
mod profiles_n3;
mod profiles_owl_language;
mod profiles_owl_semantics;
mod profiles_owl_syntax;
#[cfg(feature = "drafts")]
mod profiles_policies;
#[cfg(feature = "drafts")]
mod profiles_provenance;
mod profiles_rdf;
mod profiles_rdf_syntax;
mod profiles_rules;
mod profiles_shacl;
#[cfg(feature = "drafts")]
mod profiles_shacl_2;
#[cfg(feature = "drafts")]
mod profiles_skos;
mod profiles_sparql_protocols;
mod profiles_sparql_query;
mod profiles_sparql_results;
#[cfg(feature = "drafts")]
mod profiles_test_results;
mod publisher;
mod publisher_kind;
mod stability;
mod status;
mod table;

pub(crate) use table::{BASE, record};
pub use {
    access::Access,
    group::Group,
    option_set::OptionSet,
    product::Product,
    publisher::Publisher,
    publisher_kind::PublisherKind,
    stability::Stability,
    status::Status,
};
