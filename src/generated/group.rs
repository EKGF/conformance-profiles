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
    /// RDF and RDFS entailment: What follows from an RDF graph, with and
    /// without the RDF Schema vocabulary.
    Entailment,
    /// Sets of recognized datatypes: Which datatypes a reasoner recognizes.
    Datatypes,
    /// OWL 2 language: Which OWL 2 ontologies are allowed.
    OwlLanguage,
    /// OWL semantics and rules: What follows from an OWL ontology.
    OwlSemantics,
    /// SPARQL 1.0 and 1.1: Queries of SPARQL 1.0, and queries, updates,
    /// protocols and result formats of SPARQL 1.1.
    Sparql11,
    /// SPARQL 1.2: Queries, updates, rules, protocols and result formats of
    /// SPARQL 1.2.
    Sparql12,
    /// SHACL 1.0: Validation with SHACL of 2017 and its extensions.
    Shacl10,
    /// SHACL 1.2: the parts of SHACL 1.2.
    Shacl12,
    /// RIF and SPARQL 1.2 RL: Rule languages of the W3C.
    Rules,
    /// Datalog: Levels of Datalog, by what a rule can contain.
    Datalog,
    /// Notation3: the rule language Notation3 and its built-in functions.
    N3,
    /// RDF syntaxes: Text formats for RDF graphs and datasets.
    RdfSyntax,
    /// OWL syntaxes: Text formats for OWL 2 ontologies.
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
    /// Vocabularies: Vocabularies for RDF data that many organizations share. A
    /// claim is about data that uses the words, or about a product that makes,
    /// reads or checks such data.
    Vocabularies,
}

impl Group {
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Rdf,
            Self::Entailment,
            Self::Datatypes,
            Self::OwlLanguage,
            Self::OwlSemantics,
            Self::Sparql11,
            Self::Sparql12,
            Self::Shacl10,
            Self::Shacl12,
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
            Self::Vocabularies,
        ]
    }

    /// The name for programs, such as in a file.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Rdf => "rdf",
            Self::Entailment => "entailment",
            Self::Datatypes => "datatypes",
            Self::OwlLanguage => "owl-language",
            Self::OwlSemantics => "owl-semantics",
            Self::Sparql11 => "sparql11",
            Self::Sparql12 => "sparql12",
            Self::Shacl10 => "shacl10",
            Self::Shacl12 => "shacl12",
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
            Self::Vocabularies => "vocabularies",
        }
    }

    /// The name for people, in English.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rdf => "RDF data model",
            Self::Entailment => "RDF and RDFS entailment",
            Self::Datatypes => "Sets of recognized datatypes",
            Self::OwlLanguage => "OWL 2 language",
            Self::OwlSemantics => "OWL semantics and rules",
            Self::Sparql11 => "SPARQL 1.0 and 1.1",
            Self::Sparql12 => "SPARQL 1.2",
            Self::Shacl10 => "SHACL 1.0",
            Self::Shacl12 => "SHACL 1.2",
            Self::Rules => "RIF and SPARQL 1.2 RL",
            Self::Datalog => "Datalog",
            Self::N3 => "Notation3",
            Self::RdfSyntax => "RDF syntaxes",
            Self::OwlSyntax => "OWL syntaxes",
            Self::LpgStandards => "Property graphs: standards",
            Self::LpgCommunity => "Property graphs: languages of a community",
            Self::LpgFormats => "Property graphs: formats of a community",
            Self::LpgProducts => {
                "Property graphs: languages and formats of a product"
            },
            Self::Compatibility => "Compatibility profiles",
            Self::Vocabularies => "Vocabularies",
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
                 Schema vocabulary."
            },
            Self::Datatypes => "Which datatypes a reasoner recognizes.",
            Self::OwlLanguage => "Which OWL 2 ontologies are allowed.",
            Self::OwlSemantics => "What follows from an OWL ontology.",
            Self::Sparql11 => {
                "Queries of SPARQL 1.0, and queries, updates, protocols and \
                 result formats of SPARQL 1.1."
            },
            Self::Sparql12 => {
                "Queries, updates, rules, protocols and result formats of \
                 SPARQL 1.2."
            },
            Self::Shacl10 => {
                "Validation with SHACL of 2017 and its extensions."
            },
            Self::Shacl12 => "The parts of SHACL 1.2.",
            Self::Rules => "Rule languages of the W3C.",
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
            Self::Vocabularies => {
                "Vocabularies for RDF data that many organizations share. A \
                 claim is about data that uses the words, or about a product \
                 that makes, reads or checks such data."
            },
        }
    }

    /// The address of the term.
    #[must_use]
    pub const fn iri(self) -> Iri {
        match self { Self::Rdf => Iri::new("https://ekgf.org/conformance-profiles/terms#group-rdf"),Self::Entailment => Iri::new("https://ekgf.org/conformance-profiles/terms#group-entailment"),Self::Datatypes => Iri::new("https://ekgf.org/conformance-profiles/terms#group-datatypes"),Self::OwlLanguage => Iri::new("https://ekgf.org/conformance-profiles/terms#group-owl-language"),Self::OwlSemantics => Iri::new("https://ekgf.org/conformance-profiles/terms#group-owl-semantics"),Self::Sparql11 => Iri::new("https://ekgf.org/conformance-profiles/terms#group-sparql11"),Self::Sparql12 => Iri::new("https://ekgf.org/conformance-profiles/terms#group-sparql12"),Self::Shacl10 => Iri::new("https://ekgf.org/conformance-profiles/terms#group-shacl10"),Self::Shacl12 => Iri::new("https://ekgf.org/conformance-profiles/terms#group-shacl12"),Self::Rules => Iri::new("https://ekgf.org/conformance-profiles/terms#group-rules"),Self::Datalog => Iri::new("https://ekgf.org/conformance-profiles/terms#group-datalog"),Self::N3 => Iri::new("https://ekgf.org/conformance-profiles/terms#group-n3"),Self::RdfSyntax => Iri::new("https://ekgf.org/conformance-profiles/terms#group-rdf-syntax"),Self::OwlSyntax => Iri::new("https://ekgf.org/conformance-profiles/terms#group-owl-syntax"),Self::LpgStandards => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-standards"),Self::LpgCommunity => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-community"),Self::LpgFormats => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-formats"),Self::LpgProducts => Iri::new("https://ekgf.org/conformance-profiles/terms#group-lpg-products"),Self::Compatibility => Iri::new("https://ekgf.org/conformance-profiles/terms#group-compatibility"),Self::Vocabularies => Iri::new("https://ekgf.org/conformance-profiles/terms#group-vocabularies"), }
    }
}

impl std::fmt::Display for Group {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.label())
    }
}
