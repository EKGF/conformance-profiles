//! The crate says the same as `profiles.ttl`, and a released token stays.

use {
    conformance_profiles::{Profile, Stability},
    std::{fs, path::Path, process::Command},
};

fn root() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")) }

fn read(name: &str) -> String {
    fs::read_to_string(root().join(name)).expect("the file is there")
}

#[test]
fn the_made_files_are_up_to_date() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let output = Command::new(python)
        .args(["-B", "scripts/generate.py", "--check"])
        .current_dir(root())
        .output()
        .expect("this test needs Python 3");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Reads the file in another way than the generator: line by line.
#[test]
fn the_crate_has_the_tokens_of_the_source_in_the_same_order() {
    let source = read("profiles.ttl");
    let tokens: Vec<_> = source
        .split("prof:hasToken \"")
        .skip(1)
        .filter(|rest| {
            // The stability is after the token and before the next profile.
            let stability = rest.split("conf:stability conf:").nth(1);
            cfg!(feature = "drafts") ||
                stability.is_some_and(|text| text.starts_with("stable"))
        })
        .filter_map(|rest| rest.split('"').next())
        .collect();
    let profiles: Vec<_> = Profile::all().iter().map(|p| p.token()).collect();
    assert_eq!(tokens, profiles);
}

/// The lines of `released-tokens.txt` that no longer are true.
fn lost(released: &str) -> Vec<&str> {
    released
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter(|line| {
            let Some((token, iri)) = line.split_once(' ') else {
                return true;
            };
            Profile::from_token(token).map_or(true, |profile| {
                profile.iri().as_str() != iri ||
                    profile.stability() != Stability::Stable
            })
        })
        .collect()
}

#[test]
fn a_released_token_never_disappears() {
    let released = read("released-tokens.txt");
    assert_eq!(lost(&released), Vec::<&str>::new());
}

#[test]
fn the_test_for_released_tokens_sees_a_loss() {
    let same = format!("rdfs11 {}", Profile::RDFS11.iri());
    assert_eq!(
        lost(&format!("# text\n\n{same}\n")),
        Vec::<&str>::new()
    );
    for wrong in ["gone https://example.org/", "rdfs11 http://b/", "rdfs11"] {
        assert_eq!(lost(&format!("{same}\n{wrong}")), [wrong]);
    }
}

/// Before the first release the list can be empty. After that it has
/// everything, because the release has it.
#[test]
fn a_crate_that_can_be_released_has_all_tokens_in_the_list() {
    if env!("CARGO_PKG_VERSION") == "0.0.0" {
        return;
    }
    let released = read("released-tokens.txt");
    for profile in Profile::all()
        .iter()
        .filter(|profile| profile.stability() == Stability::Stable)
    {
        let line = format!("{} {}", profile.token(), profile.iri());
        assert!(
            released.lines().any(|found| found == line),
            "{line}"
        );
    }
}
