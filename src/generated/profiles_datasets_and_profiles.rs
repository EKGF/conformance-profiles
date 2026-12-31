// Made from profiles.ttl by scripts/generate.py. Do not change this file.

#[cfg(feature = "drafts")]
use super::documents_datasets_and_profiles::NOTE_DX_PROF_20191218;
#[cfg(feature = "drafts")]
use super::documents_datasets_and_profiles::REC_VOCAB_DCAT_2_20200204;
#[cfg(feature = "drafts")]
use super::documents_datasets_and_profiles::REC_VOCAB_DCAT_3_20240822;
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
    /// PROF. Profiles of standards, how they relate, and which files belong to
    /// them. This list is written with it.
    #[cfg(feature = "drafts")]
    pub const PROF: Self = Self::numbered(139);
}

#[cfg(feature = "drafts")]
pub(super) static DRAFTS: &[Record] = &[
    Record {
        token:         "dcat2",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/dcat2"),
        label:         "DCAT 2",
        description:   "Catalogues of datasets and data services. W3C has \
                        marked it as superseded by DCAT 3.",
        group:         Group::DatasetsAndProfiles,
        status:        Status::Recommendation,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &REC_VOCAB_DCAT_2_20200204,
            Iri::new("https://www.w3.org/TR/2020/REC-vocab-dcat-2-20200204/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
    Record {
        token:         "dcat3",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/dcat3"),
        label:         "DCAT 3",
        description:   "Catalogues of datasets and data services, with \
                        versions and series of datasets. The specification \
                        has four conditions for a catalogue.",
        group:         Group::DatasetsAndProfiles,
        status:        Status::Recommendation,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &REC_VOCAB_DCAT_3_20240822,
            Iri::new("https://www.w3.org/TR/2024/REC-vocab-dcat-3-20240822/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[
            #[cfg(feature = "drafts")]
            Profile::DCAT2,
        ],
        close_to:      &[],
    },
    Record {
        token:         "prof",
        iri:           Iri::new("https://ekgf.org/conformance-profiles/prof"),
        label:         "PROF",
        description:   "Profiles of standards, how they relate, and which \
                        files belong to them. This list is written with it.",
        group:         Group::DatasetsAndProfiles,
        status:        Status::Note,
        stability:     Stability::Draft,
        options:       &[],
        specification: Some(Specification::new(
            &NOTE_DX_PROF_20191218,
            Iri::new("https://www.w3.org/TR/2019/NOTE-dx-prof-20191218/"),
        )),
        compatibility: None,
        is_profile_of: &[],
        requires:      &[],
        parts:         &[],
        replaces:      &[],
        close_to:      &[],
    },
];
