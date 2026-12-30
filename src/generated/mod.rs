// Made from profiles.ttl by scripts/generate.py. Do not change this file.

//! Code that `scripts/generate.py` makes from `profiles.ttl`.

mod access;
mod documents_compatibility;
mod documents_datatypes;
mod documents_entailment;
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
mod documents_rdf;
mod documents_rdf_syntax;
mod documents_rules;
mod documents_shacl10;
#[cfg(feature = "drafts")]
mod documents_shacl12;
mod documents_sparql11;
#[cfg(feature = "drafts")]
mod documents_sparql12;
#[cfg(feature = "drafts")]
mod documents_vocabularies;
mod group;
mod option_set;
mod product;
mod profiles_compatibility;
#[cfg(feature = "drafts")]
mod profiles_datalog;
mod profiles_datatypes;
mod profiles_entailment;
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
mod profiles_rdf;
mod profiles_rdf_syntax;
mod profiles_rules;
mod profiles_shacl10;
#[cfg(feature = "drafts")]
mod profiles_shacl12;
mod profiles_sparql11;
#[cfg(feature = "drafts")]
mod profiles_sparql12;
#[cfg(feature = "drafts")]
mod profiles_vocabularies;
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
