// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_lpg_products::DOCS_AWS_AMAZON_COM_NEPTUNE_LATEST_USERGUIDE_BULK_LOAD_TUTORIAL_FORMAT_GREMLIN_HTML;
#[cfg(feature = "drafts")]
use super::documents_lpg_products::DOCS_AWS_AMAZON_COM_NEPTUNE_LATEST_USERGUIDE_BULK_LOAD_TUTORIAL_FORMAT_OPENCYPHER_HTML;
#[cfg(feature = "drafts")]
use super::documents_lpg_products::NEO4J_COM_DOCS_CYPHER_MANUAL_5_INTRODUCTION;
#[cfg(feature = "drafts")]
use super::documents_lpg_products::NEO4J_COM_DOCS_CYPHER_MANUAL_25_INTRODUCTION;
#[cfg(feature = "drafts")]
use super::documents_lpg_products::NEO4J_COM_DOCS_OPERATIONS_MANUAL_CURRENT_TUTORIAL_NEO4J_ADMIN_IMPORT;
#[cfg(feature = "drafts")]
use super::documents_lpg_products::PGQL_LANG_ORG_SPEC_2_1;
#[cfg(feature = "drafts")]
use super::documents_lpg_products::TIGERGRAPH_COM_DOCS_GSQL_REF_4_3_INTRO;
use crate::{
    Group,
    Iri,
    Profile,
    Stability,
    Status,
    record::Record,
    specification::Specification,
};

impl Profile {
    /// GSQL 4.3 (TigerGraph). Schema, loading and queries. The manual says that
    /// it also takes openCypher and the patterns of GQL.
    #[cfg(feature = "drafts")]
    pub const GSQL_4_3: Self = Self::numbered(122);
    /// Cypher 25 (Neo4j). Began as a copy of Cypher 5 with Neo4j 2025.06 and
    /// still grows, so a test also names the release of Neo4j.
    #[cfg(feature = "drafts")]
    pub const NEO4J_CYPHER_25: Self = Self::numbered(120);
    /// Cypher 5 (Neo4j). The Cypher of Neo4j 5. Frozen: no new features since
    /// Neo4j 2025.06.
    #[cfg(feature = "drafts")]
    pub const NEO4J_CYPHER_5: Self = Self::numbered(119);
    /// CSV for neo4j-admin import. CSV files with headers such as :ID, :LABEL,
    /// :START\_ID, :END\_ID and :TYPE. The format has no version of its own.
    #[cfg(feature = "drafts")]
    pub const NEO4J_IMPORT_CSV: Self = Self::numbered(123);
    /// Gremlin CSV of Amazon Neptune. The other CSV form of the same loader,
    /// for data that is used with Gremlin.
    #[cfg(feature = "drafts")]
    pub const NEPTUNE_GREMLIN_CSV: Self = Self::numbered(125);
    /// openCypher CSV of Amazon Neptune. CSV files with headers such as :ID and
    /// :START\_ID. The name is from Amazon; openCypher itself defines no CSV
    /// form.
    #[cfg(feature = "drafts")]
    pub const NEPTUNE_OPENCYPHER_CSV: Self = Self::numbered(124);
    /// PGQL 2.1 (Oracle). Graph patterns in a language based on SQL.
    #[cfg(feature = "drafts")]
    pub const PGQL_2_1: Self = Self::numbered(121);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "neo4j-cypher-5",
    iri: Iri::new("https://ekgf.org/conformance-profiles/neo4j-cypher-5"),
    label: "Cypher 5 (Neo4j)",
    description: "The Cypher of Neo4j 5. Frozen: no new features since Neo4j 2025.06.",
    group: Group::LpgProducts,
    status: Status::ProductLanguage,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&NEO4J_COM_DOCS_CYPHER_MANUAL_5_INTRODUCTION, Iri::new("https://neo4j.com/docs/cypher-manual/5/introduction/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[Profile::OPENCYPHER_9],
},Record {
    token: "neo4j-cypher-25",
    iri: Iri::new("https://ekgf.org/conformance-profiles/neo4j-cypher-25"),
    label: "Cypher 25 (Neo4j)",
    description: "Began as a copy of Cypher 5 with Neo4j 2025.06 and still grows, so a test also names the release of Neo4j.",
    group: Group::LpgProducts,
    status: Status::ProductLanguage,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&NEO4J_COM_DOCS_CYPHER_MANUAL_25_INTRODUCTION, Iri::new("https://neo4j.com/docs/cypher-manual/25/introduction/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[Profile::GQL_2024, #[cfg(feature = "drafts")] Profile::NEO4J_CYPHER_5, Profile::OPENCYPHER_2024_3],
},Record {
    token: "pgql-2.1",
    iri: Iri::new("https://ekgf.org/conformance-profiles/pgql-2.1"),
    label: "PGQL 2.1 (Oracle)",
    description: "Graph patterns in a language based on SQL.",
    group: Group::LpgProducts,
    status: Status::ProductLanguage,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&PGQL_LANG_ORG_SPEC_2_1, Iri::new("https://pgql-lang.org/spec/2.1/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[Profile::SQL_PGQ_2023],
},Record {
    token: "gsql-4.3",
    iri: Iri::new("https://ekgf.org/conformance-profiles/gsql-4.3"),
    label: "GSQL 4.3 (TigerGraph)",
    description: "Schema, loading and queries. The manual says that it also takes openCypher and the patterns of GQL.",
    group: Group::LpgProducts,
    status: Status::ProductLanguage,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&TIGERGRAPH_COM_DOCS_GSQL_REF_4_3_INTRO, Iri::new("https://www.tigergraph.com/docs/gsql-ref/4.3/intro/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[Profile::GQL_2024, Profile::OPENCYPHER_9],
},Record {
    token: "neo4j-import-csv",
    iri: Iri::new("https://ekgf.org/conformance-profiles/neo4j-import-csv"),
    label: "CSV for neo4j-admin import",
    description: "CSV files with headers such as :ID, :LABEL, :START_ID, :END_ID and :TYPE. The format has no version of its own.",
    group: Group::LpgProducts,
    status: Status::ProductFormat,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&NEO4J_COM_DOCS_OPERATIONS_MANUAL_CURRENT_TUTORIAL_NEO4J_ADMIN_IMPORT, Iri::new("https://neo4j.com/docs/operations-manual/current/tutorial/neo4j-admin-import/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "neptune-opencypher-csv",
    iri: Iri::new("https://ekgf.org/conformance-profiles/neptune-opencypher-csv"),
    label: "openCypher CSV of Amazon Neptune",
    description: "CSV files with headers such as :ID and :START_ID. The name is from Amazon; openCypher itself defines no CSV form.",
    group: Group::LpgProducts,
    status: Status::ProductFormat,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&DOCS_AWS_AMAZON_COM_NEPTUNE_LATEST_USERGUIDE_BULK_LOAD_TUTORIAL_FORMAT_OPENCYPHER_HTML, Iri::new("https://docs.aws.amazon.com/neptune/latest/userguide/bulk-load-tutorial-format-opencypher.html"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[#[cfg(feature = "drafts")] Profile::NEO4J_IMPORT_CSV],
},Record {
    token: "neptune-gremlin-csv",
    iri: Iri::new("https://ekgf.org/conformance-profiles/neptune-gremlin-csv"),
    label: "Gremlin CSV of Amazon Neptune",
    description: "The other CSV form of the same loader, for data that is used with Gremlin.",
    group: Group::LpgProducts,
    status: Status::ProductFormat,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&DOCS_AWS_AMAZON_COM_NEPTUNE_LATEST_USERGUIDE_BULK_LOAD_TUTORIAL_FORMAT_GREMLIN_HTML, Iri::new("https://docs.aws.amazon.com/neptune/latest/userguide/bulk-load-tutorial-format-gremlin.html"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
