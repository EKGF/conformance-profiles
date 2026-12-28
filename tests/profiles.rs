//! What a user of the crate relies on.

use {
    conformance_profiles::{
        Access,
        Group,
        OptionSet,
        Product,
        Profile,
        Publisher,
        PublisherKind,
        Stability,
        Status,
        UnknownProfile,
    },
    std::collections::HashSet,
};

fn all() -> impl Iterator<Item = Profile> { Profile::all().iter().copied() }

#[test]
fn every_profile_is_found_by_its_token_and_address() {
    for profile in all() {
        assert_eq!(Profile::from_token(profile.token()), Ok(profile));
        assert_eq!(
            Profile::from_iri(profile.iri().as_str()),
            Ok(profile)
        );
        assert_eq!(profile.to_string().parse(), Ok(profile));
    }
}

#[test]
fn tokens_and_addresses_are_unique() {
    let count = Profile::all().len();
    assert!(count > 0);
    assert_eq!(
        all().map(Profile::token).collect::<HashSet<_>>().len(),
        count
    );
    assert_eq!(
        all().map(Profile::iri).collect::<HashSet<_>>().len(),
        count
    );
    assert_eq!(all().collect::<HashSet<_>>().len(), count);
}

/// Small letters, digits, and single `-` or `.` between them.
fn is_token(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase()) &&
        text.split(['-', '.']).all(|part| {
            !part.is_empty() &&
                part.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

#[test]
fn tokens_have_the_pattern() {
    for wrong in ["", "Rdfs", "rdfs-", "a--b", "1a", "a b", "-a", "a_b"] {
        assert!(!is_token(wrong), "{wrong}");
    }
    for profile in all() {
        assert!(is_token(profile.token()), "{profile}");
    }
}

#[test]
fn an_address_of_our_own_is_the_base_and_the_token() {
    for profile in all() {
        let own = format!("{}{}", Profile::BASE, profile.token());
        assert_eq!(
            profile.has_own_iri(),
            profile.iri().as_str() == own
        );
    }
    assert!(Profile::RDFS11.has_own_iri());
    assert!(!Profile::RDFS.has_own_iri());
}

#[test]
fn an_unknown_token_or_address_is_a_typed_error() {
    let token = Profile::from_token("RDFS11").expect_err("case matters");
    assert_eq!(token, UnknownProfile::Token("RDFS11".to_owned()));
    assert_eq!(
        token.to_string(),
        "no conformance profile has the token \"RDFS11\""
    );
    let iri = Profile::from_iri("rdfs11").expect_err("a token is no address");
    assert_eq!(iri, UnknownProfile::Iri("rdfs11".to_owned()));
    assert_eq!(
        iri.to_string(),
        "no conformance profile has the address \"rdfs11\""
    );
    assert!(Profile::from_token("").is_err());
}

#[test]
fn no_relation_goes_in_a_circle() {
    for profile in all() {
        for direct in profile.is_profile_of() {
            assert!(
                !direct.is_same_or_profile_of(profile),
                "{profile}"
            );
        }
        assert!(
            !profile.requires().contains(&profile),
            "{profile}"
        );
        assert!(
            !profile.close_to().contains(&profile),
            "{profile}"
        );
    }
}

#[test]
fn every_relation_leads_to_a_known_profile() {
    for profile in all() {
        for related in [
            profile.is_profile_of(),
            profile.requires(),
            profile.parts(),
            profile.close_to(),
        ]
        .into_iter()
        .flatten()
        {
            assert!(Profile::all().contains(related), "{profile}");
        }
    }
}

#[test]
fn the_walk_goes_up_and_down() {
    let up: Vec<_> = Profile::RDFS11.is_profile_of_all().collect();
    for expected in [
        Profile::RDF11_RDF_ENTAILMENT,
        Profile::RDFS,
        Profile::RDF_ENTAILMENT,
        Profile::SIMPLE_ENTAILMENT,
    ] {
        assert_eq!(
            up.iter().filter(|found| **found == expected).count(),
            1
        );
    }
    assert!(!up.contains(&Profile::RDFS11));
    assert!(Profile::RDFS11.is_same_or_profile_of(Profile::RDFS11));
    assert!(Profile::RDFS11.is_same_or_profile_of(Profile::SIMPLE_ENTAILMENT));
    assert!(!Profile::SIMPLE_ENTAILMENT.is_same_or_profile_of(Profile::RDFS11));
    for profile in all() {
        for below in profile.profiles_all() {
            assert!(
                below.is_same_or_profile_of(profile),
                "{below} {profile}"
            );
        }
    }
    assert!(Profile::RDFS.profiles().any(|p| p == Profile::RDFS11));
}

#[test]
fn a_specification_has_its_facts() {
    let text = Profile::DATATYPES_OWL2_RL
        .specification()
        .expect("it has a specification");
    assert_eq!(
        text.title(),
        "OWL 2 Web Ontology Language Profiles"
    );
    let date = text.date().expect("it has a date");
    assert_eq!(date.to_string(), "2012-12-11");
    assert_eq!(
        (date.year(), date.month(), date.day()),
        (2012, Some(12), Some(11))
    );
    assert_eq!(text.publisher(), Publisher::W3c);
    assert_eq!(
        text.publisher().kind(),
        PublisherKind::StandardsOrganization
    );
    assert_eq!(text.access(), Access::Free);
    let part = Profile::SHACL10_CORE.specification().expect("it has one");
    assert!(part.address().as_str().ends_with("#core-components"));

    assert_ne!(Profile::RDF11.specification(), Some(text));
}

#[cfg(feature = "drafts")]
#[test]
fn a_specification_can_have_less_facts_and_cost_money() {
    let article = Profile::PD_STAR.specification().expect("an article");
    assert_eq!(
        article.date().map(|date| date.to_string()).as_deref(),
        Some("2005-10")
    );
    assert_eq!(article.version(), None);
    assert_eq!(article.access(), Access::Paid);
}

#[test]
fn a_compatibility_profile_has_a_product_and_is_no_profile_of_a_standard() {
    let copy = Profile::COMPAT_OWLRL_7_6_2_RDFS
        .compatibility()
        .expect("it copies a product");
    assert_eq!(copy.product(), Product::Owlrl);
    assert_eq!(copy.version().to_string(), "7.6.2");
    assert_eq!(
        copy.variant().map(|v| v.to_string()).as_deref(),
        Some("rdfs")
    );
    for profile in all() {
        let is_copy = profile.compatibility().is_some();
        assert_eq!(is_copy, profile.group() == Group::Compatibility);
        assert_eq!(
            is_copy,
            profile.status() == Status::ProductBehaviour
        );
        assert_eq!(is_copy, profile.token().starts_with("compat-"));
        if let Some(copy) = profile.compatibility() {
            let mut token = format!(
                "compat-{}-{}",
                copy.product().token(),
                copy.version()
            );
            if let Some(variant) = copy.variant() {
                token = format!("{token}-{variant}");
            }
            assert_eq!(profile.token(), token);
            for base in profile.is_profile_of_all() {
                assert!(base.compatibility().is_some(), "{profile} {base}");
            }
        }
    }
}

#[test]
fn a_specification_outside_the_w3c_has_the_same_facts() {
    let gql = Profile::GQL_2024;
    assert_eq!(gql.status(), Status::InternationalStandard);
    assert!(Profile::GQL_2024_MINIMUM.is_same_or_profile_of(gql));
    assert!(!Profile::OPENCYPHER_2024_3.is_same_or_profile_of(gql));
    let text = gql.specification().expect("the standard");
    assert_eq!(text.publisher(), Publisher::IsoIec);
    assert_eq!(text.access(), Access::Paid);
    assert_eq!(Profile::OPENCYPHER_2024_3.replaces(), [
        Profile::OPENCYPHER_9
    ]);
}

#[test]
fn drafts_are_there_only_with_the_feature() {
    let drafts = all().filter(|p| p.stability() == Stability::Draft).count();
    assert_eq!(drafts > 0, cfg!(feature = "drafts"));
    assert!(all().any(|p| p.stability() == Stability::Stable));
    assert_eq!(
        Profile::from_token("shacl12-core").is_ok(),
        cfg!(feature = "drafts")
    );
}

#[test]
fn a_profile_can_have_options() {
    assert_eq!(Profile::D_ENTAILMENT.options(), [
        OptionSet::RecognizedDatatypes
    ]);
    assert_eq!(
        OptionSet::RecognizedDatatypes.publisher(),
        Publisher::W3c
    );
    assert_eq!(Profile::RDF11.options(), []);
    assert_eq!(Profile::GQL_2024_MINIMUM.options(), [
        OptionSet::GqlFeatures
    ]);
}

#[cfg(feature = "drafts")]
#[test]
fn the_data_takes_no_side_about_the_parts_of_shacl_12() {
    let union = Profile::SHACL12_UNION;
    assert_eq!(union.parts().len(), 6);
    for part in union.parts() {
        assert!(!part.is_same_or_profile_of(union), "{part}");
        assert!(!union.is_same_or_profile_of(*part), "{part}");
    }
}

#[test]
fn profiles_sort_by_token_and_fill_a_column() {
    let mut sorted: Vec<_> = all().collect();
    sorted.sort_unstable();
    assert!(sorted.is_sorted_by_key(|profile| profile.token()));
    assert_eq!(format!("{:<8}|", Profile::RDFS11), "rdfs11  |");
    assert_eq!(
        format!("{:?}", Profile::RDFS11),
        "Profile(rdfs11)"
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_uses_the_token() {
    let text = serde_json::to_string(&Profile::RDFS11).expect("it writes");
    assert_eq!(text, "\"rdfs11\"");
    let read: Profile = serde_json::from_str(&text).expect("it reads");
    assert_eq!(read, Profile::RDFS11);
    for wrong in ["\"nothing\"", "7", "null"] {
        let error = serde_json::from_str::<Profile>(wrong).expect_err(wrong);
        assert!(error.is_data(), "{error}");
    }
}
