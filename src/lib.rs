#![doc = include_str!("../README.md")]

mod compatibility;
mod date;
mod error;
#[allow(
    clippy::doc_markdown,
    clippy::match_same_arms,
    reason = "the texts come from the data"
)]
mod generated;
mod iri;
mod profile;
mod record;
mod relations;
#[cfg(feature = "serde")]
mod serde_support;
mod specification;

pub use {
    compatibility::{Compatibility, Variant, Version},
    date::Date,
    error::UnknownProfile,
    generated::{Access, Group, Product, Publisher, PublisherKind, Status},
    iri::Iri,
    profile::Profile,
    specification::Specification,
};
