use crate::{
    Compatibility,
    Group,
    Iri,
    OptionSet,
    Profile,
    Specification,
    Stability,
    Status,
};

/// Everything the crate knows about one profile.
#[derive(Debug)]
pub(crate) struct Record {
    pub(crate) token:         &'static str,
    pub(crate) iri:           Iri,
    pub(crate) label:         &'static str,
    pub(crate) description:   &'static str,
    pub(crate) group:         Group,
    pub(crate) status:        Status,
    pub(crate) stability:     Stability,
    pub(crate) options:       &'static [OptionSet],
    pub(crate) specification: Option<Specification>,
    pub(crate) compatibility: Option<Compatibility>,
    pub(crate) is_profile_of: &'static [Profile],
    pub(crate) requires:      &'static [Profile],
    pub(crate) parts:         &'static [Profile],
    pub(crate) replaces:      &'static [Profile],
    pub(crate) close_to:      &'static [Profile],
}
