// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

#[cfg(feature = "drafts")]
pub(super) static W3C_CG_GITHUB_IO_N3_REPORTS_20230703: Document = Document {
    title:     "Notation3 Language",
    version:   None,
    date:      Some(Date::new(2023, Some(7), Some(3))),
    publisher: Publisher::N3CommunityGroup,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static W3C_CG_GITHUB_IO_N3_REPORTS_20230703_BUILTINS_HTML: Document =
    Document {
        title:     "Notation3 Builtin Functions",
        version:   None,
        date:      Some(Date::new(2023, Some(7), Some(3))),
        publisher: Publisher::N3CommunityGroup,
        access:    Access::Free,
    };

pub(super) static REC_RIF_CORE_20130205: Document = Document {
    title:     "RIF Core Dialect",
    version:   Some("second edition"),
    date:      Some(Date::new(2013, Some(2), Some(5))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
