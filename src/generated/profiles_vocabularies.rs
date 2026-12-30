// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_vocabularies::DUBLINCORE_ORG_SPECIFICATIONS_DUBLIN_CORE_DCMI_TERMS_2020_01_20;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::NOTE_DX_PROF_20191218;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::NOTE_EARL10_SCHEMA_20170202;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::OMG_ORG_SPEC_DPROD_1_0_BETA2;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::REC_ODRL_MODEL_20180215;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::REC_ODRL_VOCAB_20180215;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::REC_PROV_CONSTRAINTS_20130430;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::REC_PROV_O_20130430;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::REC_SKOS_REFERENCE_20090818;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::REC_VOCAB_DCAT_2_20200204;
#[cfg(feature = "drafts")]
use super::documents_vocabularies::REC_VOCAB_DCAT_3_20240822;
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
    /// DCAT 2. Catalogues of datasets and data services. W3C has marked it as
    /// superseded by DCAT 3.
    #[cfg(feature = "drafts")]
    pub const DCAT2: Self = Self::numbered(137);
    /// DCAT 3. Catalogues of datasets and data services, with versions and
    /// series of datasets. The specification has four conditions for a
    /// catalogue.
    #[cfg(feature = "drafts")]
    pub const DCAT3: Self = Self::numbered(138);
    /// DCMI Metadata Terms. Title, creator, date, licence and other words to
    /// describe anything: the Dublin Core. The specification has no conditions
    /// for conformance.
    #[cfg(feature = "drafts")]
    pub const DCMI_TERMS_2020: Self = Self::numbered(136);
    /// DPROD 1.0. Data products: their owner, purpose, status, and the data
    /// that goes in and out. A data product conforms if it satisfies the SHACL
    /// shapes of the specification.
    #[cfg(feature = "drafts")]
    pub const DPROD10: Self = Self::numbered(139);
    /// EARL 1.0. Results of tests: who tested what, against what, and the
    /// outcome. The conditions for a report are in the Developer Guide.
    #[cfg(feature = "drafts")]
    pub const EARL10: Self = Self::numbered(145);
    /// ODRL 2.2. Policies with the core words of ODRL and also its common
    /// words, such as kinds of actions and limits in time.
    #[cfg(feature = "drafts")]
    pub const ODRL22: Self = Self::numbered(143);
    /// ODRL 2.2 Core. What may, must not and must be done with something, with
    /// only the core words of ODRL.
    #[cfg(feature = "drafts")]
    pub const ODRL22_CORE: Self = Self::numbered(142);
    /// PROF. Profiles of standards, how they relate, and which files belong to
    /// them. This list is written with it.
    #[cfg(feature = "drafts")]
    pub const PROF: Self = Self::numbered(144);
    /// PROV-CONSTRAINTS. Which descriptions of an origin are valid. For
    /// example, nothing is used before it exists.
    #[cfg(feature = "drafts")]
    pub const PROV_CONSTRAINTS: Self = Self::numbered(141);
    /// PROV-O. Where something came from: who made it, when, with what, and
    /// from what.
    #[cfg(feature = "drafts")]
    pub const PROV_O: Self = Self::numbered(140);
    /// SKOS. Lists of terms, such as a thesaurus or a classification. Data must
    /// not contradict the data model of SKOS, with its integrity conditions.
    #[cfg(feature = "drafts")]
    pub const SKOS: Self = Self::numbered(135);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[Record {
    token: "skos",
    iri: Iri::new("https://ekgf.org/conformance-profiles/skos"),
    label: "SKOS",
    description: "Lists of terms, such as a thesaurus or a classification. Data must not contradict the data model of SKOS, with its integrity conditions.",
    group: Group::Vocabularies,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_SKOS_REFERENCE_20090818, Iri::new("https://www.w3.org/TR/2009/REC-skos-reference-20090818/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "dcmi-terms-2020",
    iri: Iri::new("https://ekgf.org/conformance-profiles/dcmi-terms-2020"),
    label: "DCMI Metadata Terms",
    description: "Title, creator, date, licence and other words to describe anything: the Dublin Core. The specification has no conditions for conformance.",
    group: Group::Vocabularies,
    status: Status::DcmiRecommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&DUBLINCORE_ORG_SPECIFICATIONS_DUBLIN_CORE_DCMI_TERMS_2020_01_20, Iri::new("https://www.dublincore.org/specifications/dublin-core/dcmi-terms/2020-01-20/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "dcat2",
    iri: Iri::new("https://ekgf.org/conformance-profiles/dcat2"),
    label: "DCAT 2",
    description: "Catalogues of datasets and data services. W3C has marked it as superseded by DCAT 3.",
    group: Group::Vocabularies,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_VOCAB_DCAT_2_20200204, Iri::new("https://www.w3.org/TR/2020/REC-vocab-dcat-2-20200204/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "dcat3",
    iri: Iri::new("https://ekgf.org/conformance-profiles/dcat3"),
    label: "DCAT 3",
    description: "Catalogues of datasets and data services, with versions and series of datasets. The specification has four conditions for a catalogue.",
    group: Group::Vocabularies,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_VOCAB_DCAT_3_20240822, Iri::new("https://www.w3.org/TR/2024/REC-vocab-dcat-3-20240822/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[#[cfg(feature = "drafts")] Profile::DCAT2],
    close_to: &[],
},Record {
    token: "dprod10",
    iri: Iri::new("https://ekgf.org/conformance-profiles/dprod10"),
    label: "DPROD 1.0",
    description: "Data products: their owner, purpose, status, and the data that goes in and out. A data product conforms if it satisfies the SHACL shapes of the specification.",
    group: Group::Vocabularies,
    status: Status::BetaSpecification,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&OMG_ORG_SPEC_DPROD_1_0_BETA2, Iri::new("https://www.omg.org/spec/DPROD/1.0/Beta2/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "prov-o",
    iri: Iri::new("https://ekgf.org/conformance-profiles/prov-o"),
    label: "PROV-O",
    description: "Where something came from: who made it, when, with what, and from what.",
    group: Group::Vocabularies,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_PROV_O_20130430, Iri::new("https://www.w3.org/TR/2013/REC-prov-o-20130430/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "prov-constraints",
    iri: Iri::new("https://ekgf.org/conformance-profiles/prov-constraints"),
    label: "PROV-CONSTRAINTS",
    description: "Which descriptions of an origin are valid. For example, nothing is used before it exists.",
    group: Group::Vocabularies,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_PROV_CONSTRAINTS_20130430, Iri::new("https://www.w3.org/TR/2013/REC-prov-constraints-20130430/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "odrl22-core",
    iri: Iri::new("http://www.w3.org/ns/odrl/2/core"),
    label: "ODRL 2.2 Core",
    description: "What may, must not and must be done with something, with only the core words of ODRL.",
    group: Group::Vocabularies,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_ODRL_MODEL_20180215, Iri::new("https://www.w3.org/TR/2018/REC-odrl-model-20180215/"))),
    compatibility: None,
    is_profile_of: &[#[cfg(feature = "drafts")] Profile::ODRL22],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "odrl22",
    iri: Iri::new("https://ekgf.org/conformance-profiles/odrl22"),
    label: "ODRL 2.2",
    description: "Policies with the core words of ODRL and also its common words, such as kinds of actions and limits in time.",
    group: Group::Vocabularies,
    status: Status::Recommendation,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&REC_ODRL_VOCAB_20180215, Iri::new("https://www.w3.org/TR/2018/REC-odrl-vocab-20180215/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "prof",
    iri: Iri::new("https://ekgf.org/conformance-profiles/prof"),
    label: "PROF",
    description: "Profiles of standards, how they relate, and which files belong to them. This list is written with it.",
    group: Group::Vocabularies,
    status: Status::Note,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&NOTE_DX_PROF_20191218, Iri::new("https://www.w3.org/TR/2019/NOTE-dx-prof-20191218/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
},Record {
    token: "earl10",
    iri: Iri::new("https://ekgf.org/conformance-profiles/earl10"),
    label: "EARL 1.0",
    description: "Results of tests: who tested what, against what, and the outcome. The conditions for a report are in the Developer Guide.",
    group: Group::Vocabularies,
    status: Status::Note,
    stability: Stability::Draft,
    options: &[],
    specification: Some(Specification::new(&NOTE_EARL10_SCHEMA_20170202, Iri::new("https://www.w3.org/TR/2017/NOTE-EARL10-Schema-20170202/"))),
    compatibility: None,
    is_profile_of: &[],
    requires: &[],
    parts: &[],
    replaces: &[],
    close_to: &[],
}];
