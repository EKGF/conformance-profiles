use crate::{Compatibility, Group, Iri, Profile, Specification, Status};

/// Everything the crate knows about one profile.
#[derive(Debug)]
pub(crate) struct Record {
    pub(crate) token:         &'static str,
    pub(crate) iri:           Iri,
    pub(crate) label:         &'static str,
    pub(crate) description:   &'static str,
    pub(crate) group:         Group,
    pub(crate) status:        Status,
    pub(crate) specification: Option<Specification>,
    pub(crate) compatibility: Option<Compatibility>,
    pub(crate) is_profile_of: &'static [Profile],
    pub(crate) requires:      &'static [Profile],
    pub(crate) parts:         &'static [Profile],
    pub(crate) close_to:      &'static [Profile],
}
