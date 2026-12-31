// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_SPARQL11_HTTP_RDF_UPDATE_20130321: Document = Document {
    title:     "SPARQL 1.1 Graph Store HTTP Protocol",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_PROTOCOL_20130321: Document = Document {
    title:     "SPARQL 1.1 Protocol",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_SERVICE_DESCRIPTION_20130321: Document =
    Document {
        title:     "SPARQL 1.1 Service Description",
        version:   Some("1.1"),
        date:      Some(Date::new(2013, Some(3), Some(21))),
        publisher: Publisher::W3c,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_GRAPH_STORE_PROTOCOL_20261119: Document =
    Document {
        title:     "SPARQL 1.2 Graph Store Protocol",
        version:   Some("1.2"),
        date:      Some(Date::new(2026, Some(11), Some(19))),
        publisher: Publisher::W3c,
        access:    Access::Free,
    };

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_PROTOCOL_20261225: Document = Document {
    title:     "SPARQL 1.2 Protocol",
    version:   Some("1.2"),
    date:      Some(Date::new(2026, Some(12), Some(25))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

#[cfg(feature = "drafts")]
pub(super) static WD_SPARQL12_SERVICE_DESCRIPTION_20261202: Document =
    Document {
        title:     "SPARQL 1.2 Service Description",
        version:   Some("1.2"),
        date:      Some(Date::new(2026, Some(12), Some(2))),
        publisher: Publisher::W3c,
        access:    Access::Free,
    };
