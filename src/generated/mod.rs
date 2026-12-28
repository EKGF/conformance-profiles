// Made from profiles.ttl by scripts/generate.py. Do not change this file.

//! Code that `scripts/generate.py` makes from `profiles.ttl`.

mod access;
mod group;
mod product;
mod profiles_compatibility;
mod profiles_datalog;
mod profiles_datatypes;
mod profiles_entailment;
mod profiles_owl_language;
mod profiles_owl_semantics;
mod profiles_owl_syntax;
mod profiles_rdf;
mod profiles_rdf_syntax;
mod profiles_rules;
mod profiles_shacl10;
mod profiles_shacl12;
mod profiles_sparql11;
mod profiles_sparql12;
mod publisher;
mod publisher_kind;
mod status;
mod table;

pub(crate) use table::{BASE, record};
pub use {
    access::Access,
    group::Group,
    product::Product,
    publisher::Publisher,
    publisher_kind::PublisherKind,
    status::Status,
};
