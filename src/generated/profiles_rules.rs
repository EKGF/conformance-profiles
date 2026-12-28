// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::profiles_sparql11::REC_SPARQL11_ENTAILMENT_20130321,
    crate::{
        Access,
        Date,
        Group,
        Iri,
        Profile,
        Publisher,
        Status,
        record::Record,
        specification::{Document, Specification},
    },
};

pub(super) static W3C_CG_GITHUB_IO_N3_REPORTS_20230703: Document = Document {
    title:     "Notation3 Language",
    version:   None,
    date:      Some(Date::new(2023, Some(7), Some(3))),
    publisher: Publisher::N3CommunityGroup,
    access:    Access::Free,
};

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

impl Profile {
    /// Notation3. Language: RDF with formulas, variables and rules. Reasoning
    /// with it is a second type of test.
    pub const N3: Self = Self::numbered(61);
    /// Notation3 built-in functions. The functions of Notation3, a separate
    /// document of the same group.
    pub const N3_BUILTINS: Self = Self::numbered(62);
    /// RIF Core. Datalog with frames, IRIs, XML Schema datatypes and the
    /// built-in functions of RIF DTB.
    pub const RIF_CORE: Self = Self::numbered(63);
    /// RIF Core entailment in SPARQL. The regime that a query uses with a RIF
    /// document. Not the language itself.
    pub const RIF_CORE_ENTAILMENT: Self = Self::numbered(64);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "n3",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/n3"),
        label:         "Notation3",
        description:   "Language: RDF with formulas, variables and rules. \
                        Reasoning with it is a second type of test.",
        group:         Group::Rules,
        status:        Status::CommunityGroupReport,
        specification: Some(Specification::new(
            &W3C_CG_GITHUB_IO_N3_REPORTS_20230703,
            Iri::new("https://w3c-cg.github.io/N3/reports/20230703/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "n3-builtins",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/n3-builtins",
        ),
        label:         "Notation3 built-in functions",
        description:   "The functions of Notation3, a separate document of \
                        the same group.",
        group:         Group::Rules,
        status:        Status::CommunityGroupReport,
        specification: Some(Specification::new(
            &W3C_CG_GITHUB_IO_N3_REPORTS_20230703_BUILTINS_HTML,
            Iri::new(
                "https://w3c-cg.github.io/N3/reports/20230703/builtins.html",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[Profile::N3],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "rif-core",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/rif-core",
        ),
        label:         "RIF Core",
        description:   "Datalog with frames, IRIs, XML Schema datatypes and \
                        the built-in functions of RIF DTB.",
        group:         Group::Rules,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_RIF_CORE_20130205,
            Iri::new("https://www.w3.org/TR/2013/REC-rif-core-20130205/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        close_to:      &[],
    },
    Record {
        token:         "rif-core-entailment",
        iri:           Iri::new("http://www.w3.org/ns/entailment/RIF"),
        label:         "RIF Core entailment in SPARQL",
        description:   "The regime that a query uses with a RIF document. Not \
                        the language itself.",
        group:         Group::Rules,
        status:        Status::Recommendation,
        specification: Some(Specification::new(
            &REC_SPARQL11_ENTAILMENT_20130321,
            Iri::new(
                "https://www.w3.org/TR/2013/REC-sparql11-entailment-20130321/",
            ),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[Profile::RIF_CORE],
        parts:         &[],
        close_to:      &[],
    },
];
