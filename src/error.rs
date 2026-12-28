use std::{error::Error, fmt};

/// There is no profile with this token or address.
///
/// It can be a mistake, or a profile that a later version of this crate has.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnknownProfile {
    /// No profile has this token.
    Token(String),
    /// No profile has this address.
    Iri(String),
}

impl fmt::Display for UnknownProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token(text) => {
                write!(f, "no conformance profile has the token {text:?}")
            },
            Self::Iri(text) => {
                write!(
                    f,
                    "no conformance profile has the address {text:?}"
                )
            },
        }
    }
}

impl Error for UnknownProfile {}
