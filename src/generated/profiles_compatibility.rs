// Made from profiles.ttl by scripts/generate.py. Do not change this file.

use {
    super::documents_compatibility::{
        GITHUB_COM_RDFLIB_OWL_RL_TREE_V7_6_2,
        GITHUB_COM_RDFLIB_PYSHACL_TREE_V0_40_2,
        GITHUB_COM_RDFLIB_RDFLIB_TREE_7_6_0,
    },
    crate::{
        Group,
        Iri,
        Product,
        Profile,
        Stability,
        Status,
        compatibility::{Compatibility, Variant, Version},
        record::Record,
        specification::Specification,
    },
};

#[cfg(feature = "drafts")]
use super::documents_compatibility::DOCS_OXFORDSEMANTIC_TECH_7_7_REASONING_HTML;

impl Profile {
    /// owlrl 7.6.2, RDFS and OWL 2 RL. The closure class
    /// RDFS\_OWLRL\_Semantics.
    pub const COMPAT_OWLRL_7_6_2_BOTH: Self = Self::numbered(53);
    /// owlrl 7.6.2, OWL 2 RL. The closure class OWLRL\_Semantics.
    pub const COMPAT_OWLRL_7_6_2_OWLRL: Self = Self::numbered(52);
    /// owlrl 7.6.2, RDFS. The closure class RDFS\_Semantics.
    pub const COMPAT_OWLRL_7_6_2_RDFS: Self = Self::numbered(51);
    /// pySHACL 0.40.2. Validation without inference, the default. Advanced
    /// features and JavaScript are off by default; a test that needs them has
    /// to say so.
    pub const COMPAT_PYSHACL_0_40_2: Self = Self::numbered(54);
    /// pySHACL 0.40.2, inference both. Inference option "both", also written
    /// "all" and "rdfsowlrl". pySHACL uses its own class
    /// CustomRDFSOWLRLSemantics here.
    pub const COMPAT_PYSHACL_0_40_2_BOTH: Self = Self::numbered(57);
    /// pySHACL 0.40.2, inference owlrl. Inference option "owlrl". pySHACL uses
    /// the class OWLRL\_Semantics of owlrl, and asks for owlrl 7.6.2 or a later
    /// 7.x.
    pub const COMPAT_PYSHACL_0_40_2_OWLRL: Self = Self::numbered(56);
    /// pySHACL 0.40.2, inference rdfs. Inference option "rdfs". pySHACL uses
    /// its own class CustomRDFSSemantics here, not RDFS\_Semantics of owlrl.
    pub const COMPAT_PYSHACL_0_40_2_RDFS: Self = Self::numbered(55);
    /// rdflib 7.6.0. Terms, graphs, reading, writing and SPARQL as rdflib does
    /// them.
    pub const COMPAT_RDFLIB_7_6_0: Self = Self::numbered(58);
    /// RDFox 7.7, Datalog. The rule language as the documentation of RDFox
    /// describes it: triples in the default graph and in named graphs, NOT,
    /// AGGREGATE, BIND, FILTER and SKOLEM, with the stratification of RDFox.
    #[cfg(feature = "drafts")]
    pub const COMPAT_RDFOX_7_7_DATALOG: Self = Self::numbered(134);
}

pub(super) static RECORDS: &[Record] = &[
    Record {
        token:         "compat-owlrl-7.6.2-rdfs",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-owlrl-7.6.2-rdfs",
        ),
        label:         "owlrl 7.6.2, RDFS",
        description:   "The closure class RDFS_Semantics.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_OWL_RL_TREE_V7_6_2,
            Iri::new("https://github.com/RDFLib/OWL-RL/tree/v7.6.2"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Owlrl,
            Version::new("7.6.2"),
            Some(Variant::new("rdfs")),
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[Profile::RDFS11],
    },
    Record {
        token:         "compat-owlrl-7.6.2-owlrl",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-owlrl-7.6.2-owlrl",
        ),
        label:         "owlrl 7.6.2, OWL 2 RL",
        description:   "The closure class OWLRL_Semantics.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_OWL_RL_TREE_V7_6_2,
            Iri::new("https://github.com/RDFLib/OWL-RL/tree/v7.6.2"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Owlrl,
            Version::new("7.6.2"),
            Some(Variant::new("owlrl")),
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[Profile::OWL2_RL_RDF_RULES],
    },
    Record {
        token:         "compat-owlrl-7.6.2-both",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-owlrl-7.6.2-both",
        ),
        label:         "owlrl 7.6.2, RDFS and OWL 2 RL",
        description:   "The closure class RDFS_OWLRL_Semantics.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_OWL_RL_TREE_V7_6_2,
            Iri::new("https://github.com/RDFLib/OWL-RL/tree/v7.6.2"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Owlrl,
            Version::new("7.6.2"),
            Some(Variant::new("both")),
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[
            #[cfg(feature = "drafts")]
            Profile::OWL2_RL_RDF_RULES_RDFS,
        ],
    },
    Record {
        token:         "compat-pyshacl-0.40.2",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2",
        ),
        label:         "pySHACL 0.40.2",
        description:   "Validation without inference, the default. Advanced \
                        features and JavaScript are off by default; a test \
                        that needs them has to say so.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_PYSHACL_TREE_V0_40_2,
            Iri::new("https://github.com/RDFLib/pySHACL/tree/v0.40.2"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Pyshacl,
            Version::new("0.40.2"),
            None,
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[
            Profile::SHACL10_AF,
            Profile::SHACL10_CORE,
            Profile::SHACL10_JS,
            Profile::SHACL10_SPARQL,
        ],
    },
    Record {
        token:         "compat-pyshacl-0.40.2-rdfs",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2-rdfs",
        ),
        label:         "pySHACL 0.40.2, inference rdfs",
        description:   "Inference option \"rdfs\". pySHACL uses its own class \
                        CustomRDFSSemantics here, not RDFS_Semantics of owlrl.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_PYSHACL_TREE_V0_40_2,
            Iri::new("https://github.com/RDFLib/pySHACL/tree/v0.40.2"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Pyshacl,
            Version::new("0.40.2"),
            Some(Variant::new("rdfs")),
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[Profile::COMPAT_PYSHACL_0_40_2],
    },
    Record {
        token:         "compat-pyshacl-0.40.2-owlrl",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2-owlrl",
        ),
        label:         "pySHACL 0.40.2, inference owlrl",
        description:   "Inference option \"owlrl\". pySHACL uses the class \
                        OWLRL_Semantics of owlrl, and asks for owlrl 7.6.2 or \
                        a later 7.x.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_PYSHACL_TREE_V0_40_2,
            Iri::new("https://github.com/RDFLib/pySHACL/tree/v0.40.2"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Pyshacl,
            Version::new("0.40.2"),
            Some(Variant::new("owlrl")),
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[
            Profile::COMPAT_OWLRL_7_6_2_OWLRL,
            Profile::COMPAT_PYSHACL_0_40_2,
        ],
    },
    Record {
        token:         "compat-pyshacl-0.40.2-both",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-pyshacl-0.40.2-both",
        ),
        label:         "pySHACL 0.40.2, inference both",
        description:   "Inference option \"both\", also written \"all\" and \
                        \"rdfsowlrl\". pySHACL uses its own class \
                        CustomRDFSOWLRLSemantics here.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_PYSHACL_TREE_V0_40_2,
            Iri::new("https://github.com/RDFLib/pySHACL/tree/v0.40.2"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Pyshacl,
            Version::new("0.40.2"),
            Some(Variant::new("both")),
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[Profile::COMPAT_PYSHACL_0_40_2],
    },
    Record {
        token:         "compat-rdflib-7.6.0",
        iri:           Iri::new(
            "https://ekgf.org/conformance-profiles/compat-rdflib-7.6.0",
        ),
        label:         "rdflib 7.6.0",
        description:   "Terms, graphs, reading, writing and SPARQL as rdflib \
                        does them.",
        group:         Group::Compatibility,
        status:        Status::ProductBehaviour,
        stability:     Stability::Stable,
        options:       &[],
        specification: Some(Specification::new(
            &GITHUB_COM_RDFLIB_RDFLIB_TREE_7_6_0,
            Iri::new("https://github.com/RDFLib/rdflib/tree/7.6.0"),
        )),
        compatibility: Some(Compatibility::new(
            Product::Rdflib,
            Version::new("7.6.0"),
            None,
        )),
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[
            Profile::RDF11,
            Profile::SPARQL11_QUERY,
            Profile::SPARQL11_UPDATE,
        ],
    },
];
#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token:         "compat-rdfox-7.7-datalog",
    iri:           Iri::new(
        "https://ekgf.org/conformance-profiles/compat-rdfox-7.7-datalog",
    ),
    label:         "RDFox 7.7, Datalog",
    description:   "The rule language as the documentation of RDFox describes \
                    it: triples in the default graph and in named graphs, \
                    NOT, AGGREGATE, BIND, FILTER and SKOLEM, with the \
                    stratification of RDFox.",
    group:         Group::Compatibility,
    status:        Status::ProductBehaviour,
    stability:     Stability::Draft,
    options:       &[],
    specification: Some(Specification::new(
        &DOCS_OXFORDSEMANTIC_TECH_7_7_REASONING_HTML,
        Iri::new("https://docs.oxfordsemantic.tech/7.7/reasoning.html"),
    )),
    compatibility: Some(Compatibility::new(
        Product::Rdfox,
        Version::new("7.7"),
        Some(Variant::new("datalog")),
    )),
    is_profile_of: &[],
    requires:      &[],
    parts:         &[],
    replaces:      &[],
    close_to:      &[
        #[cfg(feature = "drafts")]
        Profile::DATALOG_BUILT_INS,
        #[cfg(feature = "drafts")]
        Profile::DATALOG_N_ARY,
        #[cfg(feature = "drafts")]
        Profile::DATALOG_NAMED_GRAPHS,
        #[cfg(feature = "drafts")]
        Profile::DATALOG_SKOLEM_TERMS,
        #[cfg(feature = "drafts")]
        Profile::DATALOG_STRATIFIED_AGGREGATES,
    ],
}];
