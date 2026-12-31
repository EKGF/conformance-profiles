// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::{Iri, PublisherKind};

/// Who publishes a specification.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Publisher {
    /// W3C: the World Wide Web Consortium: its working groups publish the
    /// standards for RDF, OWL, SPARQL and SHACL.
    W3c,
    /// ISO and IEC: the International Organization for Standardization and the
    /// International Electrotechnical Commission. A joint committee makes GQL
    /// and SQL.
    IsoIec,
    /// OMG: the Object Management Group. Its Enterprise Knowledge Graph Forum
    /// (EKGF) works on DPROD, and also makes this list.
    Omg,
    /// EDM Council: an association of companies, many of them banks, for the
    /// management of data. It makes FIBO, and publishes a new version each
    /// quarter.
    EdmCouncil,
    /// DCMI: the Dublin Core Metadata Initiative. It makes specifications for
    /// describing documents and data.
    Dcmi,
    /// W3C RDF-DEV Community Group: a group at the W3C where anyone can take
    /// part. Its reports are not standards of the W3C.
    RdfDevCommunityGroup,
    /// openCypher project: an open project for the Cypher language. Neo4j owns
    /// the name Cypher.
    Opencypher,
    /// Apache TinkerPop: the project of the Apache Software Foundation behind
    /// Gremlin.
    Tinkerpop,
    /// GraphML working group: a group from the graph drawing community.
    Graphml,
    /// PG Format project: the authors of PG Format, PG-JSON and PG-JSONL.
    PgFormat,
    /// YARS-PG project: the authors of YARS-PG.
    YarsPg,
    /// JSON Graph Format project: the authors of JSON Graph Format.
    JsonGraph,
    /// Neo4j: the company behind the Neo4j database.
    Neo4j,
    /// Oracle: the company behind PGQL.
    Oracle,
    /// TigerGraph: the company behind the TigerGraph database.
    Tigergraph,
    /// Amazon Web Services: the company behind Amazon Neptune.
    Amazon,
    /// W3C N3 Community Group: a group at the W3C where anyone can take part.
    /// Its reports are not standards of the W3C.
    N3CommunityGroup,
    /// W3C SHACL Community Group: a group at the W3C where anyone can take
    /// part. Its reports are not standards of the W3C.
    ShaclCommunityGroup,
    /// RDFLib project: the people behind rdflib, owlrl and pySHACL.
    Rdflib,
    /// Oxford Semantic Technologies: the company behind RDFox.
    OxfordSemantic,
    /// Elsevier: the publisher of the Journal of Web Semantics.
    Elsevier,
}

impl Publisher {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::W3c,
            Self::IsoIec,
            Self::Omg,
            Self::EdmCouncil,
            Self::Dcmi,
            Self::RdfDevCommunityGroup,
            Self::Opencypher,
            Self::Tinkerpop,
            Self::Graphml,
            Self::PgFormat,
            Self::YarsPg,
            Self::JsonGraph,
            Self::Neo4j,
            Self::Oracle,
            Self::Tigergraph,
            Self::Amazon,
            Self::N3CommunityGroup,
            Self::ShaclCommunityGroup,
            Self::Rdflib,
            Self::OxfordSemantic,
            Self::Elsevier,
        ]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::W3c => "w3c",
            Self::IsoIec => "iso-iec",
            Self::Omg => "omg",
            Self::EdmCouncil => "edm-council",
            Self::Dcmi => "dcmi",
            Self::RdfDevCommunityGroup => "rdf-dev-community-group",
            Self::Opencypher => "opencypher",
            Self::Tinkerpop => "tinkerpop",
            Self::Graphml => "graphml",
            Self::PgFormat => "pg-format",
            Self::YarsPg => "yars-pg",
            Self::JsonGraph => "json-graph",
            Self::Neo4j => "neo4j",
            Self::Oracle => "oracle",
            Self::Tigergraph => "tigergraph",
            Self::Amazon => "amazon",
            Self::N3CommunityGroup => "n3-community-group",
            Self::ShaclCommunityGroup => "shacl-community-group",
            Self::Rdflib => "rdflib",
            Self::OxfordSemantic => "oxford-semantic",
            Self::Elsevier => "elsevier",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::W3c => "W3C",
            Self::IsoIec => "ISO and IEC",
            Self::Omg => "OMG",
            Self::EdmCouncil => "EDM Council",
            Self::Dcmi => "DCMI",
            Self::RdfDevCommunityGroup => "W3C RDF-DEV Community Group",
            Self::Opencypher => "openCypher project",
            Self::Tinkerpop => "Apache TinkerPop",
            Self::Graphml => "GraphML working group",
            Self::PgFormat => "PG Format project",
            Self::YarsPg => "YARS-PG project",
            Self::JsonGraph => "JSON Graph Format project",
            Self::Neo4j => "Neo4j",
            Self::Oracle => "Oracle",
            Self::Tigergraph => "TigerGraph",
            Self::Amazon => "Amazon Web Services",
            Self::N3CommunityGroup => "W3C N3 Community Group",
            Self::ShaclCommunityGroup => "W3C SHACL Community Group",
            Self::Rdflib => "RDFLib project",
            Self::OxfordSemantic => "Oxford Semantic Technologies",
            Self::Elsevier => "Elsevier",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::W3c => {
                "The World Wide Web Consortium: its working groups publish the \
                 standards for RDF, OWL, SPARQL and SHACL."
            },
            Self::IsoIec => {
                "The International Organization for Standardization and the \
                 International Electrotechnical Commission. A joint committee \
                 makes GQL and SQL."
            },
            Self::Omg => {
                "The Object Management Group. Its Enterprise Knowledge Graph \
                 Forum (EKGF) works on DPROD, and also makes this list."
            },
            Self::EdmCouncil => {
                "An association of companies, many of them banks, for the \
                 management of data. It makes FIBO, and publishes a new \
                 version each quarter."
            },
            Self::Dcmi => {
                "The Dublin Core Metadata Initiative. It makes specifications \
                 for describing documents and data."
            },
            Self::RdfDevCommunityGroup => {
                "A group at the W3C where anyone can take part. Its reports \
                 are not standards of the W3C."
            },
            Self::Opencypher => {
                "An open project for the Cypher language. Neo4j owns the name \
                 Cypher."
            },
            Self::Tinkerpop => {
                "The project of the Apache Software Foundation behind Gremlin."
            },
            Self::Graphml => "A group from the graph drawing community.",
            Self::PgFormat => "The authors of PG Format, PG-JSON and PG-JSONL.",
            Self::YarsPg => "The authors of YARS-PG.",
            Self::JsonGraph => "The authors of JSON Graph Format.",
            Self::Neo4j => "The company behind the Neo4j database.",
            Self::Oracle => "The company behind PGQL.",
            Self::Tigergraph => "The company behind the TigerGraph database.",
            Self::Amazon => "The company behind Amazon Neptune.",
            Self::N3CommunityGroup => {
                "A group at the W3C where anyone can take part. Its reports \
                 are not standards of the W3C."
            },
            Self::ShaclCommunityGroup => {
                "A group at the W3C where anyone can take part. Its reports \
                 are not standards of the W3C."
            },
            Self::Rdflib => "The people behind rdflib, owlrl and pySHACL.",
            Self::OxfordSemantic => "The company behind RDFox.",
            Self::Elsevier => "The publisher of the Journal of Web Semantics.",
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self { Self::W3c => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-w3c"),Self::IsoIec => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-iso-iec"),Self::Omg => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-omg"),Self::EdmCouncil => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-edm-council"),Self::Dcmi => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-dcmi"),Self::RdfDevCommunityGroup => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-rdf-dev-community-group"),Self::Opencypher => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-opencypher"),Self::Tinkerpop => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-tinkerpop"),Self::Graphml => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-graphml"),Self::PgFormat => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-pg-format"),Self::YarsPg => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-yars-pg"),Self::JsonGraph => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-json-graph"),Self::Neo4j => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-neo4j"),Self::Oracle => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-oracle"),Self::Tigergraph => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-tigergraph"),Self::Amazon => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-amazon"),Self::N3CommunityGroup => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-n3-community-group"),Self::ShaclCommunityGroup => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-shacl-community-group"),Self::Rdflib => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-rdflib"),Self::OxfordSemantic => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-oxford-semantic"),Self::Elsevier => Iri::new("https://ekgf.org/conformance-profiles/terms#publisher-elsevier"), }
    }

    /// The website.
    #[must_use]
    pub const fn homepage(self) -> Iri {
        match self {
            Self::W3c => Iri::new("https://www.w3.org/"),
            Self::IsoIec => Iri::new("https://www.iso.org/"),
            Self::Omg => Iri::new("https://www.omg.org/"),
            Self::EdmCouncil => Iri::new("https://edmcouncil.org/"),
            Self::Dcmi => Iri::new("https://www.dublincore.org/"),
            Self::RdfDevCommunityGroup => {
                Iri::new("https://www.w3.org/community/rdf-dev/")
            },
            Self::Opencypher => Iri::new("https://opencypher.org/"),
            Self::Tinkerpop => Iri::new("https://tinkerpop.apache.org/"),
            Self::Graphml => Iri::new("http://graphml.graphdrawing.org/"),
            Self::PgFormat => Iri::new("https://pg-format.github.io/"),
            Self::YarsPg => Iri::new("https://github.com/lszeremeta/yarspg"),
            Self::JsonGraph => Iri::new("https://jsongraphformat.info/"),
            Self::Neo4j => Iri::new("https://neo4j.com/"),
            Self::Oracle => Iri::new("https://www.oracle.com/"),
            Self::Tigergraph => Iri::new("https://www.tigergraph.com/"),
            Self::Amazon => Iri::new("https://aws.amazon.com/"),
            Self::N3CommunityGroup => {
                Iri::new("https://www.w3.org/community/n3-dev/")
            },
            Self::ShaclCommunityGroup => {
                Iri::new("https://www.w3.org/community/shacl/")
            },
            Self::Rdflib => Iri::new("https://github.com/RDFLib"),
            Self::OxfordSemantic => {
                Iri::new("https://www.oxfordsemantic.tech/")
            },
            Self::Elsevier => Iri::new("https://www.elsevier.com/"),
        }
    }

    /// What sort of publisher this is.
    #[must_use]
    pub const fn kind(self) -> PublisherKind {
        match self {
            Self::W3c => PublisherKind::StandardsOrganization,
            Self::IsoIec => PublisherKind::StandardsOrganization,
            Self::Omg => PublisherKind::StandardsOrganization,
            Self::EdmCouncil => PublisherKind::Community,
            Self::Dcmi => PublisherKind::StandardsOrganization,
            Self::RdfDevCommunityGroup => PublisherKind::Community,
            Self::Opencypher => PublisherKind::Community,
            Self::Tinkerpop => PublisherKind::Community,
            Self::Graphml => PublisherKind::Community,
            Self::PgFormat => PublisherKind::Community,
            Self::YarsPg => PublisherKind::Community,
            Self::JsonGraph => PublisherKind::Community,
            Self::Neo4j => PublisherKind::ProductMaker,
            Self::Oracle => PublisherKind::ProductMaker,
            Self::Tigergraph => PublisherKind::ProductMaker,
            Self::Amazon => PublisherKind::ProductMaker,
            Self::N3CommunityGroup => PublisherKind::Community,
            Self::ShaclCommunityGroup => PublisherKind::Community,
            Self::Rdflib => PublisherKind::ProductMaker,
            Self::OxfordSemantic => PublisherKind::ProductMaker,
            Self::Elsevier => PublisherKind::ScientificPublisher,
        }
    }
}

impl std::fmt::Display for Publisher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
