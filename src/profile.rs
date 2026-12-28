use {
    crate::{
        Compatibility,
        Group,
        Iri,
        OptionSet,
        Specification,
        Stability,
        Status,
        UnknownProfile,
        generated::{BASE, record},
        record::Record,
    },
    std::{cmp::Ordering, fmt, str::FromStr},
};

/// One of the profiles in the list.
///
/// There is a constant for each, such as [`Profile::RDFS11`]. Only this crate
/// can make one, so a `Profile` is always in the list.
///
/// # Why this is not an enum
///
/// A new profile must not break a program that uses this crate. An enum could
/// do that too, with `#[non_exhaustive]`. Then every `match` needs an arm for
/// the rest, and that is also what these constants need. So an enum would give
/// nothing extra, and it has a cost: a name such as
/// `COMPAT_OWLRL_7_6_2_RDFS` belongs to a constant, and each fact about a
/// profile would need a `match` with an arm for every profile. Here a profile
/// has one record with all its facts.
///
/// The constants work in a `match`:
///
/// ```
/// use conformance_profiles::Profile;
///
/// fn supported(profile: Profile) -> bool {
///     match profile {
///         Profile::RDFS11 | Profile::OWL2_EL => true,
///         _ => false,
///     }
/// }
/// assert!(supported(Profile::RDFS11));
/// ```
///
/// # Drafts
///
/// A token stays for ever once it is in a release. So a profile that is not
/// settled is a draft, and this crate has it only with the feature `drafts`. A
/// draft can change or disappear in every version. Do not use the feature in a
/// library that others depend on.
///
/// Profiles sort by token, so the order stays the same when others are added.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Profile(u16);

impl Profile {
    /// The address that every profile of our own starts with. The token
    /// follows it.
    pub const BASE: Iri = Iri::new(BASE);

    pub(crate) const fn numbered(number: u16) -> Self { Self(number) }

    pub(crate) fn record(self) -> &'static Record { record(self.0) }

    /// The profile with this token, such as `rdfs11`. Upper and lower case are
    /// different.
    ///
    /// # Errors
    ///
    /// When no profile has this token.
    pub fn from_token(token: &str) -> Result<Self, UnknownProfile> {
        Self::all()
            .iter()
            .copied()
            .find(|profile| profile.token() == token)
            .ok_or_else(|| UnknownProfile::Token(token.to_owned()))
    }

    /// The profile with this address. The text has to be exactly the same, so
    /// `https` is not `http`.
    ///
    /// # Errors
    ///
    /// When no profile has this address.
    pub fn from_iri(iri: &str) -> Result<Self, UnknownProfile> {
        Self::all()
            .iter()
            .copied()
            .find(|profile| profile.iri().as_str() == iri)
            .ok_or_else(|| UnknownProfile::Iri(iri.to_owned()))
    }

    /// The name for programs. It never changes, unless it is a draft.
    #[must_use]
    pub fn token(self) -> &'static str { self.record().token }

    /// The name for people, in English.
    #[must_use]
    pub fn label(self) -> &'static str { self.record().label }

    /// What the profile is, in one or a few English sentences.
    #[must_use]
    pub fn description(self) -> &'static str { self.record().description }

    /// The address. It is the publisher's own if that means exactly this
    /// profile, and otherwise ours.
    #[must_use]
    pub fn iri(self) -> Iri { self.record().iri }

    /// Whether the address is ours, and not that of a publisher of standards.
    #[must_use]
    pub fn has_own_iri(self) -> bool { self.iri().as_str().starts_with(BASE) }

    /// The part of the list that it belongs to.
    #[must_use]
    pub fn group(self) -> Group { self.record().group }

    /// How far its specification has come.
    #[must_use]
    pub fn status(self) -> Status { self.record().status }

    /// Whether the token can still change.
    #[must_use]
    pub fn stability(self) -> Stability { self.record().stability }

    /// The options that a claim for this profile can name, such as the
    /// datatypes that a reasoner recognizes. An option is a parameter of the
    /// claim and not a profile. The publisher gives the names, and this crate
    /// does not have them.
    #[must_use]
    pub fn options(self) -> &'static [OptionSet] { self.record().options }

    /// The text that says what it is. Some profiles have none, such as the
    /// levels of Datalog.
    #[must_use]
    pub fn specification(self) -> Option<Specification> {
        self.record().specification
    }

    /// The product and version that it copies, if it is a compatibility
    /// profile.
    #[must_use]
    pub fn compatibility(self) -> Option<Compatibility> {
        self.record().compatibility
    }
}

impl fmt::Display for Profile {
    /// The token.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.token())
    }
}

impl fmt::Debug for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Profile({})", self.token())
    }
}

impl Ord for Profile {
    fn cmp(&self, other: &Self) -> Ordering { self.token().cmp(other.token()) }
}

impl PartialOrd for Profile {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl FromStr for Profile {
    type Err = UnknownProfile;

    /// Reads a token.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::from_token(text)
    }
}
