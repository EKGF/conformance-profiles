#![doc = include_str!("../README.md")]

mod compatibility;
mod date;
mod error;
#[allow(
    clippy::doc_markdown,
    clippy::match_same_arms,
    reason = "the texts come from the data"
)]
#[cfg_attr(
    not(feature = "drafts"),
    allow(unused_imports, reason = "some are only for drafts")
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
    generated::{
        Access,
        Group,
        OptionSet,
        Product,
        Publisher,
        PublisherKind,
        Stability,
        Status,
    },
    iri::Iri,
    profile::Profile,
    specification::Specification,
};
