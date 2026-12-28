// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static ISO_ORG_STANDARD_76120_HTML: Document = Document {
    title:     "ISO/IEC 39075:2024, GQL",
    version:   Some("first edition"),
    date:      Some(Date::new(2024, Some(4), Some(12))),
    publisher: Publisher::IsoIec,
    access:    Access::Paid,
};

pub(super) static ISO_ORG_STANDARD_79473_HTML: Document = Document {
    title:     "ISO/IEC 9075-16:2023, Property Graph Queries (SQL/PGQ)",
    version:   Some("first edition"),
    date:      Some(Date::new(2023, Some(6), Some(1))),
    publisher: Publisher::IsoIec,
    access:    Access::Paid,
};
