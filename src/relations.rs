use {crate::Profile, std::collections::VecDeque};

impl Profile {
    /// The profiles that this one is directly a profile of.
    ///
    /// For a language it means: every document of this profile is also a
    /// document of the other. For reasoning: everything that follows under the
    /// other also follows under this one. It says nothing about what does NOT
    /// follow.
    #[must_use]
    pub fn is_profile_of(self) -> &'static [Self] {
        self.record().is_profile_of
    }

    /// Everything that this one is a profile of, also through others: the
    /// nearest first, and each profile once.
    pub fn is_profile_of_all(self) -> impl Iterator<Item = Self> {
        Walk::new(self, |profile| profile.is_profile_of().to_vec())
    }

    /// The profiles that are directly a profile of this one.
    pub fn profiles(self) -> impl Iterator<Item = Self> {
        Self::all()
            .iter()
            .copied()
            .filter(move |other| other.is_profile_of().contains(&self))
    }

    /// Every profile of this one, also through others: the nearest first, and
    /// each profile once.
    pub fn profiles_all(self) -> impl Iterator<Item = Self> {
        Walk::new(self, |profile| profile.profiles().collect())
    }

    /// Whether this is the other one, or a profile of it, also through others.
    #[must_use]
    pub fn is_same_or_profile_of(self, other: Self) -> bool {
        self == other || self.is_profile_of_all().any(|found| found == other)
    }

    /// The profiles that a product also needs for this one, without being
    /// profiles of each other.
    #[must_use]
    pub fn requires(self) -> &'static [Self] { self.record().requires }

    /// The parts, if this profile is made of others.
    #[must_use]
    pub fn parts(self) -> &'static [Self] { self.record().parts }

    /// Older versions that this one takes the place of. It is not a profile of
    /// them if something was removed.
    #[must_use]
    pub fn replaces(self) -> &'static [Self] { self.record().replaces }

    /// Profiles that have much in common with this one, where neither is a
    /// profile of the other. A compatibility profile names the standards here
    /// that its product is about.
    ///
    /// The list has it at one side only. Ask the other profile too if you
    /// need both.
    #[must_use]
    pub fn close_to(self) -> &'static [Self] { self.record().close_to }
}

/// Goes through a relation, the nearest profiles first.
struct Walk<Next> {
    next:  Next,
    found: Vec<Profile>,
    queue: VecDeque<Profile>,
}

impl<Next: Fn(Profile) -> Vec<Profile>> Walk<Next> {
    fn new(start: Profile, next: Next) -> Self {
        let mut walk =
            Self { next, found: vec![start], queue: VecDeque::new() };
        walk.add_after(start);
        walk
    }

    fn add_after(&mut self, profile: Profile) {
        for following in (self.next)(profile) {
            if !self.found.contains(&following) {
                self.found.push(following);
                self.queue.push_back(following);
            }
        }
    }
}

impl<Next: Fn(Profile) -> Vec<Profile>> Iterator for Walk<Next> {
    type Item = Profile;

    fn next(&mut self) -> Option<Profile> {
        let profile = self.queue.pop_front()?;
        self.add_after(profile);
        Some(profile)
    }
}

#[cfg(test)]
mod tests {
    use {super::Walk, crate::Profile};

    #[test]
    fn a_walk_ends_in_a_circle_and_gives_each_profile_once() {
        let circle = |profile| {
            match profile {
                Profile::RDFS => vec![Profile::RDF11, Profile::OWL2_DL],
                _ => vec![Profile::RDFS, Profile::RDF11, Profile::OWL2_DL],
            }
        };
        let found: Vec<_> = Walk::new(Profile::RDFS, circle).collect();
        assert_eq!(found, [Profile::RDF11, Profile::OWL2_DL]);
    }
}
