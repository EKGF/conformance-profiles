// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::profiles_owl_language::REC_OWL2_SYNTAX_20121211,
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

pub(super) static REC_OWL2_XML_SERIALIZATION_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language XML Serialization",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static NOTE_OWL2_MANCHESTER_SYNTAX_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Manchester Syntax",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

pub(super) static REC_OWL2_MAPPING_TO_RDF_20121211: Document = Document {
    title:     "OWL 2 Web Ontology Language Mapping to RDF Graphs",
    version:   Some("2 (second edition)"),
    date:      Some(Date::new(2012, Some(12), Some(11))),
    publisher: Publisher::W3c,
    access:    Access::Free,
};

impl Profile {
    /// OWL 2 Functional-Style Syntax. The text form of the structural
    /// specification.
    pub const OWL2_FUNCTIONAL: Self = Self::numbered(82);
    /// OWL 2 Manchester Syntax. A readable text form.
    pub const OWL2_MANCHESTER: Self = Self::numbered(84);
    /// OWL 2 Mapping to RDF Graphs. From an ontology to RDF and back. Needed to
    /// compare the syntaxes.
    pub const OWL2_RDF_MAPPING: Self = Self::numbered(85);
    /// OWL 2 XML Serialization (OWL/XML). OWL in XML. Not RDF/XML.
    pub const OWL2_XML: Self = Self::numbered(83);
}

pub(super) static RECORDS: &[Record] = &[Record {
    token: "owl2-functional",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-functional"),
    label: "OWL 2 Functional-Style Syntax",
    description: "The text form of the structural specification.",
    group: Group::OwlSyntax,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_OWL2_SYNTAX_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "owl2-xml",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-xml"),
    label: "OWL 2 XML Serialization (OWL/XML)",
    description: "OWL in XML. Not RDF/XML.",
    group: Group::OwlSyntax,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_OWL2_XML_SERIALIZATION_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-xml-serialization-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "owl2-manchester",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-manchester"),
    label: "OWL 2 Manchester Syntax",
    description: "A readable text form.",
    group: Group::OwlSyntax,
    status: Status::Note,
    specification: Some(Specification::new(&NOTE_OWL2_MANCHESTER_SYNTAX_20121211, Iri::new("https://www.w3.org/TR/2012/NOTE-owl2-manchester-syntax-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
},Record {
    token: "owl2-rdf-mapping",
    iri: Iri::new("https://ekgf.org/conformance-profiles/owl2-rdf-mapping"),
    label: "OWL 2 Mapping to RDF Graphs",
    description: "From an ontology to RDF and back. Needed to compare the syntaxes.",
    group: Group::OwlSyntax,
    status: Status::Recommendation,
    specification: Some(Specification::new(&REC_OWL2_MAPPING_TO_RDF_20121211, Iri::new("https://www.w3.org/TR/2012/REC-owl2-mapping-to-rdf-20121211/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    close_to: &[],
}];
