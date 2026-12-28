// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::{
        documents_owl_language::REC_OWL2_SYNTAX_20121211,
        documents_owl_syntax::{
            NOTE_OWL2_MANCHESTER_SYNTAX_20121211,
            REC_OWL2_MAPPING_TO_RDF_20121211,
            REC_OWL2_XML_SERIALIZATION_20121211,
        },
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

impl Profile {
    /// OWL 2 Functional-Style Syntax. The text form of the structural
    /// specification.
    pub const OWL2_FUNCTIONAL: Self = Self::numbered(39);
    /// OWL 2 Manchester Syntax. A readable text form.
    pub const OWL2_MANCHESTER: Self = Self::numbered(41);
    /// OWL 2 Mapping to RDF Graphs. From an ontology to RDF and back. Needed to
    /// compare the syntaxes.
    pub const OWL2_RDF_MAPPING: Self = Self::numbered(42);
    /// OWL 2 XML Serialization (OWL/XML). OWL in XML. Not RDF/XML.
    pub const OWL2_XML: Self = Self::numbered(40);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "owl2-functional",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-functional"),
    label: "OWL 2 Functional-Style Syntax",
    description: "The text form of the structural specification.",
    group: Group::OwlSyntax,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_OWL2_SYNTAX_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "owl2-xml",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-xml"),
    label: "OWL 2 XML Serialization (OWL/XML)",
    description: "OWL in XML. Not RDF/XML.",
    group: Group::OwlSyntax,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_OWL2_XML_SERIALIZATION_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-xml-serialization-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "owl2-manchester",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-manchester"),
    label: "OWL 2 Manchester Syntax",
    description: "A readable text form.",
    group: Group::OwlSyntax,
    status: Status::Note,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&NOTE_OWL2_MANCHESTER_SYNTAX_20121211, Iri::new("https://www.w3.org/TR/2012/NOTE-owl2-manchester-syntax-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "owl2-rdf-mapping",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-rdf-mapping"),
    label: "OWL 2 Mapping to RDF Graphs",
    description: "From an ontology to RDF and back. Needed to compare the syntaxes.",
    group: Group::OwlSyntax,
    status: Status::Recommendation,
    stability: Stability::Stable,
    options: &[],
    specification: Some(Specification::new(&REC_OWL2_MAPPING_TO_RDF_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-mapping-to-rdf-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
