// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_lpg_standards::{
        ISO_ORG_STANDARD_76120_HTML,
        ISO_ORG_STANDARD_79473_HTML,
    },
    crate::{
        Group,
        Iri,
        OptionSet,
        Profile,
        Stability,
        Status,
        record::Record,
        specification::Specification,
    },
};

impl Profile {
    /// GQL (ISO/IEC 39075:2024). The language of the first edition, with all
    /// optional features. Technical Corrigendum 1 of 31 July 2026 corrects it,
    /// so a test names the text that it was made for.
    pub const GQL_2024: Self = Self::numbered(43);
    /// GQL 2024, minimum conformance. Statements that use only what every
    /// implementation has to support. A claim also names the choices of the
    /// implementation, such as the version of Unicode, and can name optional
    /// features.
    pub const GQL_2024_MINIMUM: Self = Self::numbered(44);
    /// SQL/PGQ (ISO/IEC 9075-16:2023). Property graphs as views of tables, and
    /// graph patterns inside SQL. A part of SQL, not a language of its own.
    /// Technical Corrigendum 1 of 3 August 2026 corrects it.
    pub const SQL_PGQ_2023: Self = Self::numbered(45);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "gql-2024",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/gql-2024",
        ),
        label:         "GQL (ISO/IEC 39075:2024)",
        description:   "The language of the first edition, with all optional \
                        features. Technical Corrigendum 1 of 31 July 2026 \
                        corrects it, so a test names the text that it was \
                        made for.",
        group:         Group::LpgStandards,
        status:        Status::InternationalStandard,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &ISO_ORG_STANDARD_76120_HTML,
            Iri::new("https://www.iso.org/standard/76120.html"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[Profile::SQL_PGQ_2023],
    },
    Record {
        token:         "gql-2024-minimum",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/gql-2024-minimum",
        ),
        label:         "GQL 2024, minimum conformance",
        description:   "Statements that use only what every implementation \
                        has to support. A claim also names the choices of the \
                        implementation, such as the version of Unicode, and \
                        can name optional features.",
        group:         Group::LpgStandards,
        status:        Status::InternationalStandard,
        stability:     Stability::Stable,
        options:       &[OptionSet::GqlFeatures],
        specification: Some(Specification::new(
            &ISO_ORG_STANDARD_76120_HTML,
            Iri::new("https://www.iso.org/standard/76120.html"),
        )),
        compatibility: None,
        is_profile_of: &[Profile::GQL_2024],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "sql-pgq-2023",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/sql-pgq-2023",
        ),
        label:         "SQL/PGQ (ISO/IEC 9075-16:2023)",
        description:   "Property graphs as views of tables, and graph \
                        patterns inside SQL. A part of SQL, not a language of \
                        its own. Technical Corrigendum 1 of 3 August 2026 \
                        corrects it.",
        group:         Group::LpgStandards,
        status:        Status::InternationalStandard,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &ISO_ORG_STANDARD_79473_HTML,
            Iri::new("https://www.iso.org/standard/79473.html"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
