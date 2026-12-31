// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use crate::Iri;

/// The part of the list that a profile belongs to.
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Group {
    /// RDF data model: Graphs and datasets: which kinds of statements can be in
    /// the data.
    Rdf,
    /// RDFS and entailment: What follows from an RDF graph, with and without
    /// the RDF Schema vocabulary, and which datatypes a reasoner recognizes.
    Entailment,
    /// OWL 2 language: Which OWL 2 ontologies are allowed.
    OwlLanguage,
    /// OWL 2 semantics: What follows from an OWL ontology.
    OwlSemantics,
    /// SPARQL query and update: Questions to RDF data and changes to it, also
    /// across several services and with entailment.
    SparqlQuery,
    /// SPARQL result formats: Text formats for the answers to queries.
    SparqlResults,
    /// SPARQL protocols and services: How to send queries, updates and whole
    /// graphs over the Web, and how a service describes itself.
    SparqlProtocols,
    /// SHACL: Validation with SHACL 1.0 of 2017 and its extensions, and the
    /// parts of SHACL 1.2.
    Shacl,
    /// W3C rule languages: RIF and SPARQL 1.2 RL.
    Rules,
    /// Datalog: Levels of Datalog, by what a rule can contain.
    Datalog,
    /// Notation3: the rule language Notation3 and its built-in functions.
    N3,
    /// RDF serialization formats: Text formats for RDF graphs and datasets.
    RdfSyntax,
    /// OWL 2 syntaxes: Text formats for OWL 2 ontologies.
    OwlSyntax,
    /// Property graphs: standards: Query languages for property graphs that ISO
    /// and IEC publish.
    LpgStandards,
    /// Property graphs: languages of a community: Query languages for property
    /// graphs that a community publishes. They are not standards.
    LpgCommunity,
    /// Property graphs: formats of a community: Text and binary formats for
    /// graphs that a community publishes. They are not standards.
    LpgFormats,
    /// Property graphs: languages and formats of a product: What one company
    /// defines for its own product, and documents as such. They are not
    /// standards.
    LpgProducts,
    /// Compatibility profiles: What one version of a product does.
    Compatibility,
    /// SKOS: Lists of terms, such as a thesaurus or a classification.
    Skos,
    /// DCMI Metadata Terms: Words to describe anything: the Dublin Core.
    Dcmi,
    /// Datasets and profiles: Catalogues of datasets, and profiles of
    /// standards.
    DatasetsAndProfiles,
    /// OMG Data Product Ontology (DPROD): Data products: their owner, purpose,
    /// status and data.
    Dprod,
    /// Provenance: Where something came from: who made it, when and how.
    Provenance,
    /// Policies: What may, must not and must be done with something.
    Policies,
    /// Test results: Who tested what, and the outcome.
    TestResults,
    /// Financial Industry Business Ontology (FIBO): Words for finance:
    /// companies, contracts, products and markets.
    Fibo,
}

impl Group {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Rdf,
            Self::Entailment,
            Self::OwlLanguage,
            Self::OwlSemantics,
            Self::SparqlQuery,
            Self::SparqlResults,
            Self::SparqlProtocols,
            Self::Shacl,
            Self::Rules,
            Self::Datalog,
            Self::N3,
            Self::RdfSyntax,
            Self::OwlSyntax,
            Self::LpgStandards,
            Self::LpgCommunity,
            Self::LpgFormats,
            Self::LpgProducts,
            Self::Compatibility,
            Self::Skos,
            Self::Dcmi,
            Self::DatasetsAndProfiles,
            Self::Dprod,
            Self::Provenance,
            Self::Policies,
            Self::TestResults,
            Self::Fibo,
        ]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Rdf => "rdf",
            Self::Entailment => "entailment",
            Self::OwlLanguage => "owl-language",
            Self::OwlSemantics => "owl-semantics",
            Self::SparqlQuery => "sparql-query",
            Self::SparqlResults => "sparql-results",
            Self::SparqlProtocols => "sparql-protocols",
            Self::Shacl => "shacl",
            Self::Rules => "rules",
            Self::Datalog => "datalog",
            Self::N3 => "n3",
            Self::RdfSyntax => "rdf-syntax",
            Self::OwlSyntax => "owl-syntax",
            Self::LpgStandards => "lpg-standards",
            Self::LpgCommunity => "lpg-community",
            Self::LpgFormats => "lpg-formats",
            Self::LpgProducts => "lpg-products",
            Self::Compatibility => "compatibility",
            Self::Skos => "skos",
            Self::Dcmi => "dcmi",
            Self::DatasetsAndProfiles => "datasets-and-profiles",
            Self::Dprod => "dprod",
            Self::Provenance => "provenance",
            Self::Policies => "policies",
            Self::TestResults => "test-results",
            Self::Fibo => "fibo",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rdf => "RDF data model",
            Self::Entailment => "RDFS and entailment",
            Self::OwlLanguage => "OWL 2 language",
            Self::OwlSemantics => "OWL 2 semantics",
            Self::SparqlQuery => "SPARQL query and update",
            Self::SparqlResults => "SPARQL result formats",
            Self::SparqlProtocols => "SPARQL protocols and services",
            Self::Shacl => "SHACL",
            Self::Rules => "W3C rule languages",
            Self::Datalog => "Datalog",
            Self::N3 => "Notation3",
            Self::RdfSyntax => "RDF serialization formats",
            Self::OwlSyntax => "OWL 2 syntaxes",
            Self::LpgStandards => "Property graphs: standards",
            Self::LpgCommunity => "Property graphs: languages of a community",
            Self::LpgFormats => "Property graphs: formats of a community",
            Self::LpgProducts => {
                "Property graphs: languages and formats of a product"
            },
            Self::Compatibility => "Compatibility profiles",
            Self::Skos => "SKOS",
            Self::Dcmi => "DCMI Metadata Terms",
            Self::DatasetsAndProfiles => "Datasets and profiles",
            Self::Dprod => "OMG Data Product Ontology (DPROD)",
            Self::Provenance => "Provenance",
            Self::Policies => "Policies",
            Self::TestResults => "Test results",
            Self::Fibo => "Financial Industry Business Ontology (FIBO)",
        }
    }

    /// What it means, in English.
    #[must_use]
    pub const fn definition(self) -> &'static str {
        match self {
            Self::Rdf => {
                "Graphs and datasets: which kinds of statements can be in the \
                 data."
            },
            Self::Entailment => {
                "What follows from an RDF graph, with and without the RDF \
                 Schema vocabulary, and which datatypes a reasoner recognizes."
            },
            Self::OwlLanguage => "Which OWL 2 ontologies are allowed.",
            Self::OwlSemantics => "What follows from an OWL ontology.",
            Self::SparqlQuery => {
                "Questions to RDF data and changes to it, also across several \
                 services and with entailment."
            },
            Self::SparqlResults => "Text formats for the answers to queries.",
            Self::SparqlProtocols => {
                "How to send queries, updates and whole graphs over the Web, \
                 and how a service describes itself."
            },
            Self::Shacl => {
                "Validation with SHACL 1.0 of 2017 and its extensions, and the \
                 parts of SHACL 1.2."
            },
            Self::Rules => "RIF and SPARQL 1.2 RL.",
            Self::Datalog => "Levels of Datalog, by what a rule can contain.",
            Self::N3 => {
                "The rule language Notation3 and its built-in functions."
            },
            Self::RdfSyntax => "Text formats for RDF graphs and datasets.",
            Self::OwlSyntax => "Text formats for OWL 2 ontologies.",
            Self::LpgStandards => {
                "Query languages for property graphs that ISO and IEC publish."
            },
            Self::LpgCommunity => {
                "Query languages for property graphs that a community \
                 publishes. They are not standards."
            },
            Self::LpgFormats => {
                "Text and binary formats for graphs that a community \
                 publishes. They are not standards."
            },
            Self::LpgProducts => {
                "What one company defines for its own product, and documents \
                 as such. They are not standards."
            },
            Self::Compatibility => "What one version of a product does.",
            Self::Skos => {
                "Lists of terms, such as a thesaurus or a classification."
            },
            Self::Dcmi => "Words to describe anything: the Dublin Core.",
            Self::DatasetsAndProfiles => {
                "Catalogues of datasets, and profiles of standards."
            },
            Self::Dprod => {
                "Data products: their owner, purpose, status and data."
            },
            Self::Provenance => {
                "Where something came from: who made it, when and how."
            },
            Self::Policies => {
                "What may, must not and must be done with something."
            },
            Self::TestResults => "Who tested what, and the outcome.",
            Self::Fibo => {
                "Words for finance: companies, contracts, products and markets."
            },
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self { Self::Rdf => Iri::new("https://ekgf.org/conformance-profiles/terms#group-rdf"),Self::Entailment => Iri::new("https://ekgf.org/conformance-profiles/terms#group-entailment"),Self::OwlLanguage => Iri::new("https://ekgf.org/conformance-profiles/terms#group-owl-language"),Self::OwlSemantics => Iri::new("https://ekgf.org/conformance-profiles/terms#group-owl-semantics"),Self::SparqlQuery => Iri::new("https://ekgf.org/conformance-profiles/terms#group-sparql-query"),Self::SparqlResults => Iri::new("https://ekgf.org/conformance-profiles/terms#group-sparql-results"),Self::SparqlProtocols => Iri::new("https://ekgf.org/conformance-profiles/terms#group-sparql-protocols"),Self::Shacl => Iri::new("https://ekgf.org/conformance-profiles/terms#group-shacl"),Self::Rules => Iri::new("https://ekgf.org/conformance-profiles/terms#group-rules"),Self::Datalog => Iri::new("https://ekgf.org/conformance-profiles/terms#group-datalog"),Self::N3 => Iri::new("https://ekgf.org/conformance-profiles/terms#group-n3"),Self::RdfSyntax => Iri::new("https://ekgf.org/conformance-profiles/terms#group-rdf-syntax"),Self::OwlSyntax => Iri::new("https://ekgf.org/conformance-profiles/terms#group-owl-syntax"),Self::LpgStandards => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-standards"),Self::LpgCommunity => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-community"),Self::LpgFormats => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-formats"),Self::LpgProducts => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-products"),Self::Compatibility => Iri::new("https://ekgf.org/conformance-profiles/terms#group-compatibility"),Self::Skos => Iri::new("https://ekgf.org/conformance-profiles/terms#group-skos"),Self::Dcmi => Iri::new("https://ekgf.org/conformance-profiles/terms#group-dcmi"),Self::DatasetsAndProfiles => Iri::new("https://ekgf.org/conformance-profiles/terms#group-datasets-and-profiles"),Self::Dprod => Iri::new("https://ekgf.org/conformance-profiles/terms#group-dprod"),Self::Provenance => Iri::new("https://ekgf.org/conformance-profiles/terms#group-provenance"),Self::Policies => Iri::new("https://ekgf.org/conformance-profiles/terms#group-policies"),Self::TestResults => Iri::new("https://ekgf.org/conformance-profiles/terms#group-test-results"),Self::Fibo => Iri::new("https://ekgf.org/conformance-profiles/terms#group-fibo"), }
    }
}

impl std::fmt::Display for Group {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
