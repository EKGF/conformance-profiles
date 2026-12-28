use {
    crate::Product,
    std::{cmp::Ordering, fmt},
};

/// What a compatibility profile copies: one version of a product, in one mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Compatibility {
    product: Product,
    version: Version,
    variant: Option<Variant>,
}

impl Compatibility {
    pub(crate) const fn new(
        product: Product,
        version: Version,
        variant: Option<Variant>,
    ) -> Self {
        Self { product, version, variant }
    }

    /// The product.
    #[must_use]
    pub const fn product(self) -> Product { self.product }

    /// The version of the product.
    #[must_use]
    pub const fn version(self) -> Version { self.version }

    /// The mode of the product, if it has more than one.
    #[must_use]
    pub const fn variant(self) -> Option<Variant> { self.variant }
}

/// The version of a product: numbers with dots, such as `7.6.2`.
///
/// Versions sort by number, so `0.9` comes before `0.40`. `7.6` and `7.6.0` are
/// different versions, because a product writes only one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Version(&'static str);

impl Version {
    pub(crate) const fn new(text: &'static str) -> Self { Self(text) }

    /// The version as the product writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str { self.0 }

    /// The numbers, as text without zeros at the start.
    fn numbers(self) -> impl Iterator<Item = &'static str> {
        self.0.split('.').map(|part| part.trim_start_matches('0'))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        // A longer number is higher. No number is too large for this.
        let sizes = |text: &'static str| (text.len(), text);
        self.numbers()
            .map(sizes)
            .cmp(other.numbers().map(sizes))
            .then_with(|| self.0.cmp(other.0))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.pad(self.0) }
}

/// A mode of a product, such as `rdfs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Variant(&'static str);

impl Variant {
    pub(crate) const fn new(text: &'static str) -> Self { Self(text) }

    /// The last part of the token.
    #[must_use]
    pub const fn as_str(self) -> &'static str { self.0 }
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.pad(self.0) }
}

#[cfg(test)]
mod tests {
    use super::Version;

    #[test]
    fn versions_sort_by_number() {
        let sorted = [
            "0.9",
            "0.40",
            "0.40.2",
            "0.40.10",
            "7",
            "7.0",
            "99999999999999999999999",
        ];
        assert!(
            sorted
                .map(Version::new)
                .is_sorted_by(|left, right| left < right)
        );
    }

    #[test]
    fn versions_that_differ_only_in_zeros_are_different() {
        let (short, long) = (Version::new("1.2"), Version::new("1.02"));
        assert_ne!(short, long);
        assert_ne!(short.cmp(&long), std::cmp::Ordering::Equal);
    }
}
