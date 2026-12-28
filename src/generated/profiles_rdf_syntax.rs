// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_rdf_syntax::{
        REC_JSON_LD11_20200716,
        REC_JSON_LD11_API_20200716,
        REC_N_QUADS_20140225,
        REC_N_TRIPLES_20140225,
        REC_RDF_SYNTAX_GRAMMAR_20140225,
        REC_TRIG_20140225,
        REC_TURTLE_20140225,
    },
    crate::{
        Group,
        Iri,
        Profile,
        Stability,
        Status,
        record::Record,
        specification::Specification,
    },
};

#[cfg(feature = "drafts")]
use super::documents_rdf_syntax::CR_RDF12_N_TRIPLES_20261222;
#[cfg(feature = "drafts")]
use super::documents_rdf_syntax::WD_RDF12_N_QUADS_20261218;
#[cfg(feature = "drafts")]
use super::documents_rdf_syntax::WD_RDF12_TRIG_20261126;
#[cfg(feature = "drafts")]
use super::documents_rdf_syntax::WD_RDF12_TURTLE_20261218;
#[cfg(feature = "drafts")]
use super::documents_rdf_syntax::WD_RDF12_XML_20261210;

impl Profile {
    /// JSON-LD 1.1. The syntax. RDF in and out uses toRdf and fromRdf of the
    /// API.
    pub const JSON_LD11: Self = Self::numbered(39);
    /// JSON-LD 1.1 API. Also expand, compact, flatten, remote documents and
    /// HTML.
    pub const JSON_LD11_API: Self = Self::numbered(40);
    /// RDF 1.1 N-Quads. N-Quads without triple terms.
    pub const RDF11_N_QUADS: Self = Self::numbered(37);
    /// RDF 1.1 N-Triples. N-Triples without triple terms.
    pub const RDF11_N_TRIPLES: Self = Self::numbered(36);
    /// RDF 1.1 TriG. TriG without triple terms.
    pub const RDF11_TRIG: Self = Self::numbered(35);
    /// RDF 1.1 Turtle. Turtle without triple terms.
    pub const RDF11_TURTLE: Self = Self::numbered(34);
    /// RDF 1.1 RDF/XML. RDF/XML without triple terms.
    pub const RDF11_XML: Self = Self::numbered(38);
    /// RDF 1.2 N-Quads. N-Quads with triple terms and base direction; also the
    /// canonical form.
    #[cfg(feature = "drafts")]
    pub const RDF12_N_QUADS: Self = Self::numbered(111);
    /// RDF 1.2 N-Triples. N-Triples with triple terms and base direction; also
    /// the canonical form.
    #[cfg(feature = "drafts")]
    pub const RDF12_N_TRIPLES: Self = Self::numbered(110);
    /// RDF 1.2 TriG. TriG with triple terms and base direction.
    #[cfg(feature = "drafts")]
    pub const RDF12_TRIG: Self = Self::numbered(109);
    /// RDF 1.2 Turtle. Turtle with triple terms and base direction.
    #[cfg(feature = "drafts")]
    pub const RDF12_TURTLE: Self = Self::numbered(108);
    /// RDF 1.2 RDF/XML. RDF/XML with triple terms and base direction.
    #[cfg(feature = "drafts")]
    pub const RDF12_XML: Self = Self::numbered(112);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "rdf11-turtle",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf11-turtle",
        ),
        label:         "RDF 1.1 Turtle",
        description:   "Turtle without triple terms.",
        group:         Group::RdfSyntax,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_TURTLE_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-turtle-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12_TURTLE,
        ],
        requires:      &[Profile::RDF11],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf11-trig",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf11-trig",
        ),
        label:         "RDF 1.1 TriG",
        description:   "TriG without triple terms.",
        group:         Group::RdfSyntax,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_TRIG_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-trig-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12_TRIG,
        ],
        requires:      &[Profile::RDF11],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf11-n-triples",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf11-n-triples",
        ),
        label:         "RDF 1.1 N-Triples",
        description:   "N-Triples without triple terms.",
        group:         Group::RdfSyntax,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_N_TRIPLES_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-n-triples-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[
            Profile::RDF11_TURTLE,
            #[cfg(feature = "drafts")]
            Profile::RDF12_N_TRIPLES,
        ],
        requires:      &[Profile::RDF11],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf11-n-quads",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf11-n-quads",
        ),
        label:         "RDF 1.1 N-Quads",
        description:   "N-Quads without triple terms.",
        group:         Group::RdfSyntax,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_N_QUADS_20140225,
            Iri::new("https://www.w3.org/TR/2014/REC-n-quads-20140225/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12_N_QUADS,
        ],
        requires:      &[Profile::RDF11],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf11-xml",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf11-xml",
        ),
        label:         "RDF 1.1 RDF/XML",
        description:   "RDF/XML without triple terms.",
        group:         Group::RdfSyntax,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_RDF_SYNTAX_GRAMMAR_20140225,
            Iri::new(
                "https://www.w3.org/TR/2014/REC-rdf-syntax-grammar-20140225/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12_XML,
        ],
        requires:      &[Profile::RDF11],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "json-ld11",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/json-ld11",
        ),
        label:         "JSON-LD 1.1",
        description:   "The syntax. RDF in and out uses toRdf and fromRdf of \
                        the API.",
        group:         Group::RdfSyntax,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_JSON_LD11_20200716,
            Iri::new("https://www.w3.org/TR/2020/REC-json-ld11-20200716/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[Profile::RDF11],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "json-ld11-api",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/json-ld11-api",
        ),
        label:         "JSON-LD 1.1 API",
        description:   "Also expand, compact, flatten, remote documents and \
                        HTML.",
        group:         Group::RdfSyntax,
        status:        Status::Recommendation,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &REC_JSON_LD11_API_20200716,
            Iri::new("https://www.w3.org/TR/2020/REC-json-ld11-api-20200716/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[Profile::JSON_LD11],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "rdf12-turtle",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-turtle",
        ),
        label:         "RDF 1.2 Turtle",
        description:   "Turtle with triple terms and base direction.",
        group:         Group::RdfSyntax,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_RDF12_TURTLE_20261218,
            Iri::new("https://www.w3.org/TR/2026/WD-rdf12-turtle-20261218/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[
            #[cfg(feature = "drafts")]
            Profile::RDF12,
        ],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf12-trig",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-trig",
        ),
        label:         "RDF 1.2 TriG",
        description:   "TriG with triple terms and base direction.",
        group:         Group::RdfSyntax,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_RDF12_TRIG_20261126,
            Iri::new("https://www.w3.org/TR/2026/WD-rdf12-trig-20261126/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[
            #[cfg(feature = "drafts")]
            Profile::RDF12,
        ],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf12-n-triples",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-n-triples",
        ),
        label:         "RDF 1.2 N-Triples",
        description:   "N-Triples with triple terms and base direction; also \
                        the canonical form.",
        group:         Group::RdfSyntax,
        status:        Status::CandidateRecommendation,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &CR_RDF12_N_TRIPLES_20261222,
            Iri::new("https://www.w3.org/TR/2026/CR-rdf12-n-triples-20261222/"),
        )),
        compatibility: None,
        is_profile_of: &[
            #[cfg(feature = "drafts")]
            Profile::RDF12_TURTLE,
        ],
        requires:      &[
            #[cfg(feature = "drafts")]
            Profile::RDF12,
        ],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf12-n-quads",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-n-quads",
        ),
        label:         "RDF 1.2 N-Quads",
        description:   "N-Quads with triple terms and base direction; also \
                        the canonical form.",
        group:         Group::RdfSyntax,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_RDF12_N_QUADS_20261218,
            Iri::new("https://www.w3.org/TR/2026/WD-rdf12-n-quads-20261218/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[
            #[cfg(feature = "drafts")]
            Profile::RDF12,
        ],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "rdf12-xml",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rdf12-xml",
        ),
        label:         "RDF 1.2 RDF/XML",
        description:   "RDF/XML with triple terms and base direction.",
        group:         Group::RdfSyntax,
        status:        Status::WorkingDraft,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &WD_RDF12_XML_20261210,
            Iri::new("https://www.w3.org/TR/2026/WD-rdf12-xml-20261210/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[
            #[cfg(feature = "drafts")]
            Profile::RDF12,
        ],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
