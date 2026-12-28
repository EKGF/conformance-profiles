// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Access, Date, Publisher, specification::Document};

pub(super) static REC_RDF_SPARQL_XMLRES_20130321: Document = Document {
    title:     "SPARQL Query Results XML Format",
    version:   Some("second edition"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_ENTAILMENT_20130321: Document = Document {
    title:     "SPARQL 1.1 Entailment Regimes",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_FEDERATED_QUERY_20130321: Document = Document {
    title:     "SPARQL 1.1 Federated Query",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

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

#[cfg(feature = "drafts")]
pub(super) static REC_RDF_SPARQL_QUERY_20080115: Document = Document {
    title:     "SPARQL Query Language for RDF",
    version:   Some("1.0"),
    date:      Some(Date::new(2008, Some(1), Some(15))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_QUERY_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Language",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_RESULTS_CSV_TSV_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Results CSV and TSV Formats",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_SPARQL11_RESULTS_JSON_20130321: Document = Document {
    title:     "SPARQL 1.1 Query Results JSON Format",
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

pub(super) static REC_SPARQL11_UPDATE_20130321: Document = Document {
    title:     "SPARQL 1.1 Update",
    version:   Some("1.1"),
    date:      Some(Date::new(2013, Some(3), Some(21))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};
